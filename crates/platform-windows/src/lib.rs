//! Windows application layout and PE metadata only. No browser family or debugging parameters.
pub mod pe;

use injectra_core::{Error, ErrorKind, Result};
use pe::{PeArch, PeIntegrityRecord, inspect_pe};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct WindowsAppLayout {
    pub root_dir: PathBuf,
    pub component_dir: PathBuf,
    pub executable: PathBuf,
    pub pe_arch: Option<PeArch>,
    pub component_files: Vec<PathBuf>,
    pub resources_dirs: Vec<PathBuf>,
    pub asar_integrity: Vec<PeIntegrityRecord>,
}

/// Canonicalize a path while stripping Windows `\\?\` drive verbatim prefix so Rust paths
/// stay compatible with Node.js `fs.realpathSync`, Win32 process queries, and Chromium switches.
pub fn normalize_canonical_path(path: &Path) -> Result<PathBuf> {
    let canonical = fs::canonicalize(path)?;
    #[cfg(windows)]
    {
        if let Some(text) = canonical.to_str()
            && let Some(stripped) = text.strip_prefix(r"\\?\")
            && !stripped.starts_with(r"UNC\")
        {
            return Ok(PathBuf::from(stripped));
        }
    }
    Ok(canonical)
}

fn is_executable_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    if path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    {
        return true;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = path.metadata() {
            return (meta.permissions().mode() & 0o111) != 0;
        }
    }
    false
}

fn is_auxiliary_windows_exe(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    lower.starts_with("unins")
        || lower.starts_with("uninstall")
        || lower == "update.exe"
        || lower == "squirrel.exe"
        || lower.ends_with("_executionstub.exe")
        || lower.ends_with("_proxy.exe")
        || lower.ends_with("_helper.exe")
        || lower.ends_with("_launcher.exe")
        || lower.ends_with("_guard.exe")
        || lower.ends_with("_downloader.exe")
        || lower.ends_with("_doctor.exe")
        || lower.ends_with("cmd.exe")
        || lower.contains("updater")
        || lower.contains("crashpad")
        || lower.contains("crash_handler")
        || lower.contains("crash_reporter")
        || lower.contains("dump_reporter")
        || lower.contains("elevat")
}

fn version_sort_key(path: &Path) -> Vec<u64> {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return Vec::new();
    };
    name.split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u64>().ok())
        .collect()
}

fn file_size_or_zero(path: &Path) -> u64 {
    fs::metadata(path).map(|meta| meta.len()).unwrap_or(0)
}

fn stem_matches_dir_name(exe: &Path, dir: &Path) -> bool {
    match (
        exe.file_stem().and_then(|s| s.to_str()),
        dir.file_name().and_then(|s| s.to_str()),
    ) {
        (Some(stem), Some(dir_name)) => stem.eq_ignore_ascii_case(dir_name),
        _ => false,
    }
}

fn collect_shallow_files(root: &Path, max_depth: usize, max_entries: usize) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if files.len() >= max_entries {
            break;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut children: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        children.sort();
        for path in children {
            if files.len() >= max_entries {
                break;
            }
            if path.is_symlink() {
                continue;
            }
            if path.is_dir() {
                if depth < max_depth {
                    stack.push((path, depth + 1));
                }
            } else {
                files.push(path);
            }
        }
    }
    files
}

pub fn is_auxiliary_exe_path(path: &Path) -> bool {
    is_auxiliary_windows_exe(path)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningProcess {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub executable: PathBuf,
    pub command_line: String,
}

fn collect_pe_files(root: &Path, max_depth: usize, max_entries: usize) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if files.len() >= max_entries {
            break;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut children: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        children.sort();
        for path in children {
            if files.len() >= max_entries {
                break;
            }
            if path.is_symlink() {
                continue;
            }
            if path.is_dir() {
                if depth < max_depth {
                    stack.push((path, depth + 1));
                }
            } else if path
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("exe") || e.eq_ignore_ascii_case("dll"))
            {
                files.push(path);
            }
        }
    }
    files
}

fn version_path_key(path: &Path) -> Vec<u64> {
    let mut key = Vec::new();
    for ancestor in path.ancestors() {
        let part = version_sort_key(ancestor);
        if !part.is_empty() {
            key = part;
            break;
        }
    }
    key
}

pub fn find_v8_modules(target_path: &Path) -> Result<Vec<PathBuf>> {
    let layout = inspect_layout(target_path)?;
    let pe_files = collect_pe_files(&layout.root_dir, 4, 1024);
    let mut candidates: Vec<(bool, bool, Vec<u64>, u64, PathBuf)> = Vec::new();
    for path in pe_files {
        let is_exe = path == layout.executable;
        let in_comp = path.parent() == Some(layout.component_dir.as_path());
        let size = file_size_or_zero(&path);
        if !is_exe && size < 64 {
            continue;
        }
        candidates.push((is_exe, in_comp, version_path_key(&path), size, path));
    }
    candidates.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| b.3.cmp(&a.3))
            .then_with(|| a.4.cmp(&b.4))
    });
    let mut out = Vec::new();
    for (_, _, _, _, path) in candidates {
        if inspect_pe(&path).is_some_and(|s| s.exports_msvc_v8) {
            let normalized = normalize_canonical_path(&path).unwrap_or(path);
            if !out.iter().any(|existing| existing == &normalized) {
                out.push(normalized);
            }
        }
    }
    Ok(out)
}

pub fn parse_running_processes_json(raw: &str) -> Result<Vec<RunningProcess>> {
    let trimmed = raw.trim().trim_start_matches('\u{feff}');
    if trimmed.is_empty() || trimmed == "null" {
        return Ok(Vec::new());
    }
    let val: serde_json::Value = serde_json::from_str(trimmed).map_err(|e| {
        Error::prepare(
            ErrorKind::Protocol,
            format!("Failed to parse process enumeration JSON: {e}"),
        )
    })?;
    let items: Vec<&serde_json::Value> = if let Some(arr) = val.as_array() {
        arr.iter().collect()
    } else if val.is_object() {
        vec![&val]
    } else {
        Vec::new()
    };
    let mut out = Vec::new();
    for item in items {
        let Some(pid) = item.get("ProcessId").and_then(|v| v.as_u64()) else {
            continue;
        };
        let Some(pid) = u32::try_from(pid).ok().filter(|&p| p > 0) else {
            continue;
        };
        let Some(exe) = item.get("ExecutablePath").and_then(|v| v.as_str()) else {
            continue;
        };
        if exe.is_empty() {
            continue;
        }
        let parent_pid = item
            .get("ParentProcessId")
            .and_then(|v| v.as_u64())
            .and_then(|p| u32::try_from(p).ok());
        let command_line = item
            .get("CommandLine")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_owned();
        out.push(RunningProcess {
            pid,
            parent_pid,
            executable: PathBuf::from(exe),
            command_line,
        });
    }
    Ok(out)
}

pub fn parse_process_modules_json(raw: &str) -> Vec<PathBuf> {
    let trimmed = raw.trim().trim_start_matches('\u{feff}');
    if trimmed.is_empty() || trimmed == "null" {
        return Vec::new();
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        return Vec::new();
    };
    match val {
        serde_json::Value::Array(arr) => arr
            .into_iter()
            .filter_map(|v| v.as_str().filter(|s| !s.is_empty()).map(PathBuf::from))
            .collect(),
        serde_json::Value::String(s) if !s.is_empty() => vec![PathBuf::from(s)],
        _ => Vec::new(),
    }
}

pub fn list_running_processes() -> Result<Vec<RunningProcess>> {
    #[cfg(windows)]
    {
        let output = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8;$items=@(Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath } | Select-Object ProcessId,ParentProcessId,ExecutablePath,CommandLine);$items | ConvertTo-Json -Compress",
            ])
            .output()
            .map_err(|e| Error::prepare(ErrorKind::Connection, format!("Failed to invoke powershell.exe: {e}")))?;
        if !output.status.success() {
            return Err(Error::prepare(
                ErrorKind::Connection,
                format!(
                    "Windows process enumeration failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            ));
        }
        parse_running_processes_json(&String::from_utf8_lossy(&output.stdout))
    }
    #[cfg(not(windows))]
    {
        Err(Error::prepare(
            ErrorKind::Unsupported,
            "Windows process enumeration requires a Windows host",
        ))
    }
}

pub fn list_process_modules(_pid: u32) -> Result<Vec<PathBuf>> {
    #[cfg(windows)]
    {
        let script = format!(
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8;try{{@((Get-Process -Id {_pid} -ErrorAction Stop).Modules | ForEach-Object {{ $_.FileName }}) | ConvertTo-Json -Compress}}catch{{'[]'}}"
        );
        let output = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .output()
            .map_err(|e| {
                Error::prepare(
                    ErrorKind::Connection,
                    format!("Failed to query process modules: {e}"),
                )
            })?;
        if !output.status.success() {
            return Ok(Vec::new());
        }
        Ok(parse_process_modules_json(&String::from_utf8_lossy(
            &output.stdout,
        )))
    }
    #[cfg(not(windows))]
    {
        Err(Error::prepare(
            ErrorKind::Unsupported,
            "Windows module enumeration requires a Windows host",
        ))
    }
}

fn is_non_runtime_data_subpath(root_dir: &Path, path: &Path) -> bool {
    let Ok(rel) = path.strip_prefix(root_dir) else {
        return false;
    };
    let Some(parent) = rel.parent() else {
        return false;
    };
    parent.components().any(|comp| {
        let s = comp.as_os_str().to_string_lossy().to_ascii_lowercase();
        matches!(
            s.as_str(),
            "user data"
                | "userdata"
                | "update"
                | "update_data"
                | "updates"
                | "unpack"
                | "cache"
                | "temp"
                | "logs"
        )
    })
}

fn is_application_subpath(root_dir: &Path, path: &Path) -> bool {
    let Ok(rel) = path.strip_prefix(root_dir) else {
        return false;
    };
    rel.components().next().is_some_and(|comp| {
        comp.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case("application")
    })
}

fn relative_depth(root_dir: &Path, path: &Path) -> usize {
    path.strip_prefix(root_dir)
        .map(|rel| rel.components().count())
        .unwrap_or(usize::MAX)
}

fn select_executable(
    root_dir: &Path,
    files: &[PathBuf],
    resources_dirs: &[PathBuf],
) -> Option<PathBuf> {
    let mut ranked: Vec<(bool, bool, u64, &PathBuf)> = Vec::new();
    for (idx, res) in resources_dirs.iter().enumerate() {
        let Some(comp) = res.parent() else {
            continue;
        };
        let is_newest_component = idx == 0;
        for file in files.iter().filter(|p| {
            p.parent() == Some(comp) && is_executable_file(p) && !is_auxiliary_windows_exe(p)
        }) {
            ranked.push((
                stem_matches_dir_name(file, root_dir),
                is_newest_component,
                file_size_or_zero(file),
                file,
            ));
        }
    }
    for file in files.iter().filter(|p| {
        p.parent() == Some(root_dir) && is_executable_file(p) && !is_auxiliary_windows_exe(p)
    }) {
        ranked.push((
            stem_matches_dir_name(file, root_dir),
            false,
            file_size_or_zero(file),
            file,
        ));
    }
    ranked.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| a.3.cmp(b.3))
    });
    if let Some((_, _, _, found)) = ranked.first() {
        return Some((*found).clone());
    }

    #[derive(Eq, PartialEq)]
    struct NestedExeCandidate<'a> {
        stem_match: bool,
        in_application: bool,
        depth: usize,
        version: Vec<u64>,
        size: u64,
        path: &'a PathBuf,
    }
    let mut nested: Vec<NestedExeCandidate<'_>> = files
        .iter()
        .filter(|p| {
            is_executable_file(p)
                && !is_auxiliary_windows_exe(p)
                && !is_non_runtime_data_subpath(root_dir, p)
        })
        .map(|file| NestedExeCandidate {
            stem_match: stem_matches_dir_name(file, root_dir),
            in_application: is_application_subpath(root_dir, file),
            depth: relative_depth(root_dir, file),
            version: version_path_key(file),
            size: file_size_or_zero(file),
            path: file,
        })
        .collect();
    nested.sort_by(|a, b| {
        b.stem_match
            .cmp(&a.stem_match)
            .then_with(|| b.in_application.cmp(&a.in_application))
            .then_with(|| a.depth.cmp(&b.depth))
            .then_with(|| b.version.cmp(&a.version))
            .then_with(|| b.size.cmp(&a.size))
            .then_with(|| a.path.cmp(b.path))
    });
    if let Some(found) = nested.first() {
        return Some(found.path.clone());
    }

    let mut top_any: Vec<&PathBuf> = files
        .iter()
        .filter(|p| p.parent() == Some(root_dir) && is_executable_file(p))
        .collect();
    top_any.sort();
    if let Some(found) = top_any.first() {
        return Some((*found).clone());
    }

    files.iter().find(|p| is_executable_file(p)).cloned()
}

pub fn inspect_layout(path: &Path) -> Result<WindowsAppLayout> {
    let canonical = normalize_canonical_path(path)?;
    let (root_dir, explicit_exe) = if canonical.is_file() {
        let parent = canonical.parent().ok_or_else(|| {
            Error::prepare(
                ErrorKind::InvalidInput,
                "executable has no parent directory",
            )
        })?;
        (parent.to_path_buf(), Some(canonical))
    } else if canonical.is_dir() {
        (canonical, None)
    } else {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "target path must be a directory or executable",
        ));
    };

    let mut component_files = collect_shallow_files(&root_dir, 3, 512);
    for pe in collect_pe_files(&root_dir, 4, 1024) {
        if !component_files.iter().any(|existing| existing == &pe) {
            component_files.push(pe);
        }
    }
    let mut resources_dirs = Vec::new();
    for file in &component_files {
        let name = file
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if name == "app.asar"
            && let Some(parent) = file.parent()
            && !resources_dirs.iter().any(|d| d == parent)
        {
            resources_dirs.push(parent.to_path_buf());
        } else if name == "package.json"
            && file
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                == Some("app")
            && let Some(res) = file.parent().and_then(|p| p.parent())
            && !resources_dirs.iter().any(|d| d == res)
        {
            resources_dirs.push(res.to_path_buf());
        }
    }
    resources_dirs.sort_by(|a, b| {
        let ka = a.parent().map(version_sort_key).unwrap_or_default();
        let kb = b.parent().map(version_sort_key).unwrap_or_default();
        kb.cmp(&ka).then_with(|| b.cmp(a))
    });

    let executable = explicit_exe
        .or_else(|| select_executable(&root_dir, &component_files, &resources_dirs))
        .ok_or_else(|| {
            Error::prepare(
                ErrorKind::Unsupported,
                "Unsupported: no executable or recognized Web UI host architecture in target path",
            )
        })?;

    let component_dir = executable
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root_dir.clone());

    let pe_summary = inspect_pe(&executable);
    let pe_arch = pe_summary.as_ref().map(|s| s.arch);
    let mut asar_integrity = pe_summary.map(|s| s.asar_integrity).unwrap_or_default();

    if asar_integrity.is_empty() {
        for file in component_files
            .iter()
            .filter(|p| {
                p.parent() == Some(component_dir.as_path())
                    && p.extension()
                        .and_then(|s| s.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("dll"))
            })
            .take(32)
        {
            if let Some(summary) = inspect_pe(file)
                && !summary.asar_integrity.is_empty()
            {
                asar_integrity = summary.asar_integrity;
                break;
            }
        }
    }

    Ok(WindowsAppLayout {
        root_dir,
        component_dir,
        executable,
        pe_arch,
        component_files,
        resources_dirs,
        asar_integrity,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_real_host_exe_over_squirrel_or_execution_stub_in_versioned_layout() {
        let dir = std::env::temp_dir().join(format!(
            "injectra-win-layout-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let ver_dir = dir.join("app-1.17.0");
        let res_dir = ver_dir.join("resources");
        fs::create_dir_all(&res_dir).unwrap();
        fs::write(dir.join("Update.exe"), b"MZ").unwrap();
        fs::write(ver_dir.join("squirrel.exe"), b"MZ").unwrap();
        fs::write(ver_dir.join("Host_ExecutionStub.exe"), b"MZ").unwrap();
        fs::write(ver_dir.join("Host.exe"), b"MZ").unwrap();
        fs::write(res_dir.join("app.asar"), b"asar").unwrap();

        let layout = inspect_layout(&dir).unwrap();
        assert_eq!(layout.executable.file_name().unwrap(), "Host.exe");
        assert_eq!(layout.resources_dirs.len(), 1);
        assert_eq!(layout.component_dir.file_name().unwrap(), "app-1.17.0");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prefers_newest_version_and_root_named_host_over_helpers() {
        let dir = std::env::temp_dir().join(format!(
            "injectra-win-multiver-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let app_root = dir.join("SampleApp");
        let old_res = app_root.join("7.5.2.1065").join("resources");
        let new_res = app_root.join("7.5.4.1068").join("resources");
        fs::create_dir_all(&old_res).unwrap();
        fs::create_dir_all(&new_res).unwrap();
        fs::write(old_res.join("app.asar"), b"asar").unwrap();
        fs::write(new_res.join("app.asar"), b"asar").unwrap();
        fs::write(app_root.join("7.5.2.1065").join("apollocmd.exe"), b"MZ").unwrap();
        fs::write(app_root.join("7.5.4.1068").join("apollocmd.exe"), b"MZ").unwrap();
        fs::write(
            app_root.join("7.5.4.1068").join("sampleapp.exe"),
            vec![b'M', b'Z', 0, 0, 0, 0],
        )
        .unwrap();
        fs::write(app_root.join("sampleapp.exe"), b"MZ").unwrap();

        let layout = inspect_layout(&app_root).unwrap();
        assert_eq!(layout.executable.file_name().unwrap(), "sampleapp.exe");
        assert_eq!(layout.component_dir.file_name().unwrap(), "7.5.4.1068");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn falls_back_to_root_host_when_version_dir_only_has_helpers() {
        let dir = std::env::temp_dir().join(format!(
            "injectra-win-root-fallback-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let app_root = dir.join("StreamApp");
        let ver_res = app_root.join("8.8.0").join("resources");
        fs::create_dir_all(&ver_res).unwrap();
        fs::write(ver_res.join("app.asar"), b"asar").unwrap();
        fs::write(app_root.join("8.8.0").join("app_shell_updater.exe"), b"MZ").unwrap();
        fs::write(app_root.join("8.8.0").join("dump_reporter.exe"), b"MZ").unwrap();
        fs::write(app_root.join("streamapp.exe"), vec![b'M', b'Z', 1, 2]).unwrap();
        fs::write(app_root.join("streamapp_guard.exe"), vec![b'M', b'Z', 1]).unwrap();

        let layout = inspect_layout(&app_root).unwrap();
        assert_eq!(layout.executable.file_name().unwrap(), "streamapp.exe");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_process_and_module_json_arrays_and_singletons() {
        let arr = r#"[{"ProcessId":1234,"ParentProcessId":100,"ExecutablePath":"D:\\exe\\QQ\\QQ.exe","CommandLine":"\"D:\\exe\\QQ\\QQ.exe\" --flag"}]"#;
        let parsed = parse_running_processes_json(arr).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].pid, 1234);
        assert_eq!(parsed[0].parent_pid, Some(100));
        assert_eq!(parsed[0].executable, PathBuf::from(r"D:\exe\QQ\QQ.exe"));

        let single = "\u{feff}{\"ProcessId\":42,\"ParentProcessId\":1,\"ExecutablePath\":\"C:\\\\App\\\\app.exe\",\"CommandLine\":null}";
        let parsed_single = parse_running_processes_json(single).unwrap();
        assert_eq!(parsed_single.len(), 1);
        assert_eq!(parsed_single[0].pid, 42);
        assert_eq!(parsed_single[0].command_line, "");

        let mods = parse_process_modules_json(
            r#"["D:\\exe\\QQ\\QQ.exe","D:\\exe\\QQ\\versions\\9.9.37\\QQNT.dll"]"#,
        );
        assert_eq!(mods.len(), 2);
        assert!(parse_process_modules_json("null").is_empty());
    }

    #[test]
    fn merges_nested_pe_files_even_when_hundreds_of_pak_files_exist() {
        let dir = std::env::temp_dir().join(format!(
            "injectra-win-nested-pe-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let app_root = dir.join("Browser");
        let ver_dir = app_root.join("Application").join("158.0.1.0");
        let locales_dir = ver_dir.join("AAA_Locales");
        fs::create_dir_all(&locales_dir).unwrap();
        for idx in 0..550 {
            fs::write(locales_dir.join(format!("locale_{idx:04}.pak")), b"pak").unwrap();
        }
        fs::write(app_root.join("Application").join("browser.exe"), b"MZ").unwrap();
        let core_dll = ver_dir.join("chrome.dll");
        fs::write(&core_dll, b"MZ").unwrap();

        let layout = inspect_layout(&app_root).unwrap();
        let canonical_core = normalize_canonical_path(&core_dll).unwrap();
        assert!(layout.component_files.iter().any(|p| p == &canonical_core));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prefers_application_main_exe_over_user_data_updater() {
        let dir = std::env::temp_dir().join(format!(
            "injectra-win-doubao-layout-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let app_root = dir.join("Doubao");
        fs::create_dir_all(app_root.join("Application").join("app")).unwrap();
        fs::create_dir_all(app_root.join("User Data").join("update_data")).unwrap();
        fs::create_dir_all(app_root.join("User Data").join("update").join("unpack")).unwrap();

        let main_exe = app_root.join("Application").join("Doubao.exe");
        fs::write(&main_exe, b"MZ").unwrap();
        fs::write(
            app_root.join("Application").join("app").join("Doubao.dll"),
            b"MZ",
        )
        .unwrap();
        fs::write(
            app_root.join("Application").join("app").join("Doubao.exe"),
            b"MZ",
        )
        .unwrap();
        fs::write(
            app_root
                .join("User Data")
                .join("update_data")
                .join("update.exe"),
            b"MZ",
        )
        .unwrap();
        fs::write(
            app_root
                .join("User Data")
                .join("update")
                .join("unpack")
                .join("Doubao.exe"),
            vec![b'M', b'Z', 1, 2, 3, 4],
        )
        .unwrap();

        let layout = inspect_layout(&app_root).unwrap();
        assert_eq!(
            layout.executable,
            normalize_canonical_path(&main_exe).unwrap()
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
