//! macOS application metadata only. No browser family or debugging parameters.
use injectra_core::{Error, ErrorKind, Result};
use std::{
    collections::HashMap,
    ffi::OsString,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningProcess {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub executable: PathBuf,
    pub command_line: String,
}

pub fn parse_ps_comm_output(raw: &str) -> Vec<(u32, Option<u32>, PathBuf)> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let Some((pid_str, rest)) = trimmed.split_once(char::is_whitespace) else {
            continue;
        };
        let Ok(pid) = pid_str.parse::<u32>() else {
            continue;
        };
        let rest = rest.trim_start();
        let Some((ppid_str, comm)) = rest.split_once(char::is_whitespace) else {
            continue;
        };
        let ppid = ppid_str.parse::<u32>().ok();
        let exe = comm.trim();
        if !exe.is_empty() {
            out.push((pid, ppid, PathBuf::from(exe)));
        }
    }
    out
}

pub fn parse_ps_args_output(raw: &str) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let Some((pid_str, args)) = trimmed.split_once(char::is_whitespace) else {
            continue;
        };
        if let Ok(pid) = pid_str.parse::<u32>() {
            map.insert(pid, args.trim_start().to_owned());
        }
    }
    map
}

pub fn parse_lsof_names(raw: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for line in raw.lines() {
        if let Some(path) = line.strip_prefix('n')
            && path.starts_with('/')
        {
            let pb = PathBuf::from(path);
            if !out.iter().any(|existing| existing == &pb) {
                out.push(pb);
            }
        }
    }
    out
}

pub fn list_running_processes() -> Result<Vec<RunningProcess>> {
    if !cfg!(target_os = "macos") {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "macOS process enumeration supports macOS only",
        ));
    }
    let comm_out = Command::new("/bin/ps")
        .args(["-axo", "pid=,ppid=,comm="])
        .output()?;
    let args_out = Command::new("/bin/ps")
        .args(["-axo", "pid=,args="])
        .output()?;
    if !comm_out.status.success() {
        return Err(Error::prepare(
            ErrorKind::Connection,
            format!(
                "macOS ps enumeration failed: {}",
                String::from_utf8_lossy(&comm_out.stderr).trim()
            ),
        ));
    }
    let args_map = parse_ps_args_output(&String::from_utf8_lossy(&args_out.stdout));
    let mut processes = Vec::new();
    for (pid, parent_pid, executable) in
        parse_ps_comm_output(&String::from_utf8_lossy(&comm_out.stdout))
    {
        let command_line = args_map
            .get(&pid)
            .cloned()
            .unwrap_or_else(|| executable.to_string_lossy().into_owned());
        processes.push(RunningProcess {
            pid,
            parent_pid,
            executable,
            command_line,
        });
    }
    Ok(processes)
}

pub fn list_process_mapped_files(pid: u32) -> Vec<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    let Ok(output) = Command::new("/usr/sbin/lsof")
        .args(["-Fn", "-p", &pid.to_string()])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    parse_lsof_names(&String::from_utf8_lossy(&output.stdout))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameworkInfo {
    pub dir_name: String,
    pub bundle_id: Option<String>,
    pub version: Option<String>,
    pub executable: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodeSignSummary {
    pub signed: bool,
    pub adhoc: bool,
    pub hardened_runtime: bool,
    pub sandboxed: bool,
    pub allow_dyld_env: bool,
    pub disable_library_validation: bool,
    pub get_task_allow: bool,
}

#[derive(Debug, Clone)]
pub struct ApplicationInfo {
    pub bundle_path: PathBuf,
    pub executable: PathBuf,
    pub bundle_id: Option<String>,
    pub version: Option<String>,
    pub frameworks: Vec<OsString>,
    pub framework_details: Vec<FrameworkInfo>,
    pub resources_dir: PathBuf,
    pub linked_libraries: Vec<String>,
    pub codesign: CodeSignSummary,
}

fn read_plist_raw(plist_path: &Path, key: &str) -> Option<String> {
    let escaped = key.replace('.', "\\.");
    let output = Command::new("/usr/bin/plutil")
        .args(["-extract", &escaped, "raw", "-o", "-"])
        .arg(plist_path)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

fn read_xml_bool(xml_bytes: &[u8], key: &str) -> bool {
    let escaped = key.replace('.', "\\.");
    let Ok(mut child) = Command::new("/usr/bin/plutil")
        .args(["-extract", &escaped, "raw", "-o", "-", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(xml_bytes);
    }
    let Ok(output) = child.wait_with_output() else {
        return false;
    };
    output.status.success()
        && String::from_utf8(output.stdout)
            .map(|s| s.trim() == "true")
            .unwrap_or(false)
}

fn inspect_framework(app: &Path, dir: &Path, dir_name: String) -> FrameworkInfo {
    let base = {
        let current = dir.join("Versions/Current");
        if current.is_dir() {
            current
        } else {
            dir.to_path_buf()
        }
    };
    let plist = base.join("Resources/Info.plist");
    let (bundle_id, version, exe_name) = if plist.is_file() {
        (
            read_plist_raw(&plist, "CFBundleIdentifier"),
            read_plist_raw(&plist, "CFBundleShortVersionString")
                .or_else(|| read_plist_raw(&plist, "CFBundleVersion")),
            read_plist_raw(&plist, "CFBundleExecutable"),
        )
    } else {
        (None, None, None)
    };
    let executable = exe_name.and_then(|name| {
        if name.is_empty() || name.contains('/') || name == "." || name == ".." {
            return None;
        }
        let candidate = base.join(name).canonicalize().ok()?;
        if candidate.starts_with(app) && candidate.is_file() {
            Some(candidate)
        } else {
            None
        }
    });
    FrameworkInfo {
        dir_name,
        bundle_id,
        version,
        executable,
    }
}

fn inspect_linked_libraries(executable: &Path) -> Vec<String> {
    let Ok(output) = Command::new("/usr/bin/otool")
        .arg("-L")
        .arg(executable)
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }
            Some(
                trimmed
                    .split(" (")
                    .next()
                    .unwrap_or(trimmed)
                    .trim()
                    .to_owned(),
            )
        })
        .collect()
}

fn inspect_codesign(app: &Path) -> CodeSignSummary {
    let mut summary = CodeSignSummary::default();
    if let Ok(output) = Command::new("/usr/bin/codesign")
        .args(["-dv"])
        .arg(app)
        .output()
    {
        summary.signed = output.status.success();
        let stderr = String::from_utf8_lossy(&output.stderr);
        for line in stderr.lines() {
            let trimmed = line.trim();
            if trimmed == "Signature=adhoc" {
                summary.adhoc = true;
            }
            if (trimmed.starts_with("CodeDirectory") || trimmed.contains("flags="))
                && trimmed.contains("(runtime)")
            {
                summary.hardened_runtime = true;
            }
        }
    }
    if let Ok(output) = Command::new("/usr/bin/codesign")
        .args(["-d", "--entitlements", "-", "--xml"])
        .arg(app)
        .output()
        && output.status.success()
        && !output.stdout.is_empty()
    {
        let xml = &output.stdout;
        summary.sandboxed = read_xml_bool(xml, "com.apple.security.app-sandbox");
        summary.allow_dyld_env = read_xml_bool(
            xml,
            "com.apple.security.cs.allow-dyld-environment-variables",
        );
        summary.disable_library_validation =
            read_xml_bool(xml, "com.apple.security.cs.disable-library-validation");
        summary.get_task_allow = read_xml_bool(xml, "com.apple.security.get-task-allow")
            || read_xml_bool(xml, "get-task-allow");
    }
    summary
}

pub fn inspect_app(app: &Path) -> Result<ApplicationInfo> {
    if !cfg!(target_os = "macos") {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "macOS bundle metadata inspection supports macOS only",
        ));
    }
    let app = app.canonicalize()?;
    if app.extension().and_then(|s| s.to_str()) != Some("app") {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "expected a .app bundle",
        ));
    }
    let info_plist = app.join("Contents/Info.plist");
    let output = Command::new("/usr/bin/plutil")
        .args(["-extract", "CFBundleExecutable", "raw", "-o", "-"])
        .arg(&info_plist)
        .output()?;
    if !output.status.success() {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "cannot read CFBundleExecutable from Info.plist",
        ));
    }
    let name = String::from_utf8(output.stdout)
        .map_err(|e| Error::prepare(ErrorKind::InvalidInput, e.to_string()).caused_by(e))?;
    let name = name.trim();
    if name.is_empty() || name.contains('/') || name == "." || name == ".." {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "invalid bundle executable name",
        ));
    }
    let executable = app.join("Contents/MacOS").join(name).canonicalize()?;
    if !executable.starts_with(&app) || !executable.is_file() {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "bundle executable escapes bundle or is missing",
        ));
    }
    let bundle_id = read_plist_raw(&info_plist, "CFBundleIdentifier");
    let version = read_plist_raw(&info_plist, "CFBundleShortVersionString")
        .or_else(|| read_plist_raw(&info_plist, "CFBundleVersion"));

    let dir = app.join("Contents/Frameworks");
    let mut frameworks = Vec::new();
    let mut framework_details = Vec::new();
    if dir.exists() {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                let file_name = entry.file_name();
                let dir_name = file_name.to_string_lossy().into_owned();
                if dir_name.ends_with(".framework") {
                    framework_details.push(inspect_framework(&app, &path, dir_name));
                }
                frameworks.push(file_name);
            }
        }
    }
    let resources_dir = app.join("Contents/Resources");
    let linked_libraries = inspect_linked_libraries(&executable);
    let codesign = inspect_codesign(&app);

    Ok(ApplicationInfo {
        bundle_path: app,
        executable,
        bundle_id,
        version,
        frameworks,
        framework_details,
        resources_dir,
        linked_libraries,
        codesign,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ps_comm_args_and_lsof_paths() {
        let comm = "  123     1 /Applications/My App.app/Contents/MacOS/My App\n  456   123 /Applications/My App.app/Contents/Frameworks/My App Helper (Renderer).app/Contents/MacOS/My App Helper (Renderer)\n";
        let args = "  123 /Applications/My App.app/Contents/MacOS/My App --remote-debugging-port=9222\n  456 /Applications/My App.app/Contents/Frameworks/My App Helper (Renderer).app/Contents/MacOS/My App Helper (Renderer) --type=renderer\n";
        let comms = parse_ps_comm_output(comm);
        let arg_map = parse_ps_args_output(args);
        assert_eq!(comms.len(), 2);
        assert_eq!(comms[0].0, 123);
        assert_eq!(comms[0].1, Some(1));
        assert_eq!(
            comms[0].2,
            PathBuf::from("/Applications/My App.app/Contents/MacOS/My App")
        );
        assert!(arg_map[&123].contains("--remote-debugging-port=9222"));

        let lsof = "p123\nfcwd\nn/tmp\nftxt\nn/Applications/My App.app/Contents/Frameworks/Electron Framework.framework/Electron Framework\n";
        let mapped = parse_lsof_names(lsof);
        assert_eq!(mapped.len(), 2);
        assert!(mapped[1].to_string_lossy().contains("Electron Framework"));
    }
}
