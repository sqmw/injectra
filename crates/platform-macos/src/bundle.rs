use crate::{
    codesign::{CodeSignSummary, inspect_codesign},
    macho::inspect_linked_libraries,
};
use injectra_core::{Error, ErrorKind, Result};
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameworkInfo {
    pub dir_name: String,
    pub bundle_id: Option<String>,
    pub version: Option<String>,
    pub executable: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct ApplicationInfo {
    pub bundle_path: PathBuf,
    pub executable: PathBuf,
    pub alternate_executables: Vec<PathBuf>,
    pub framework_details: Vec<FrameworkInfo>,
    pub nested_components: Vec<PathBuf>,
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

/// Return true when `path` is a regular file beginning with the macOS Finder
/// bookmark/alias header (`book\0\0\0\0mark\0\0\0\0`).
pub fn is_finder_alias_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut header = [0u8; 16];
    matches!(file.read_exact(&mut header), Ok(())) && &header == b"book\0\0\0\0mark\0\0\0\0"
}

/// Locate the nearest enclosing `.app` bundle directory for either a `.app` bundle path
/// or any nested executable/resource inside `<App>.app/Contents/...`.
pub fn find_enclosing_app_bundle(path: &Path) -> Option<PathBuf> {
    for ancestor in path.ancestors() {
        if ancestor.extension().and_then(|s| s.to_str()) == Some("app")
            && ancestor.is_dir()
            && (ancestor.join("Contents/Info.plist").is_file()
                || ancestor.join("Contents/MacOS").is_dir())
        {
            return Some(ancestor.to_path_buf());
        }
    }
    None
}

fn is_macos_executable_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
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

fn macho_header_is_shared_library(hdr: &[u8; 16]) -> Option<bool> {
    let magic = [hdr[0], hdr[1], hdr[2], hdr[3]];
    let filetype = match magic {
        // MH_MAGIC / MH_MAGIC_64 (little-endian on x86_64/arm64)
        [0xce, 0xfa, 0xed, 0xfe] | [0xcf, 0xfa, 0xed, 0xfe] => {
            u32::from_le_bytes([hdr[12], hdr[13], hdr[14], hdr[15]])
        }
        // MH_CIGAM / MH_CIGAM_64 (big-endian)
        [0xfe, 0xed, 0xfa, 0xce] | [0xfe, 0xed, 0xfa, 0xcf] => {
            u32::from_be_bytes([hdr[12], hdr[13], hdr[14], hdr[15]])
        }
        _ => return None,
    };
    // MH_DYLIB (6), MH_DYLINKER (7), MH_BUNDLE (8), MH_DYLIB_STUB (9)
    Some(matches!(filetype, 6..=9))
}

fn is_macos_shared_library(path: &Path) -> bool {
    if path.extension().and_then(|s| s.to_str()).is_some_and(|e| {
        e.eq_ignore_ascii_case("dylib")
            || e.eq_ignore_ascii_case("so")
            || e.eq_ignore_ascii_case("bundle")
    }) {
        return true;
    }
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; 32];
    let Ok(read) = file.read(&mut head) else {
        return false;
    };
    if read < 16 {
        return false;
    }
    let first16: [u8; 16] = head[..16].try_into().unwrap();
    if let Some(is_lib) = macho_header_is_shared_library(&first16) {
        return is_lib;
    }
    // Universal / Fat Mach-O (FAT_MAGIC = 0xCAFEBABE, FAT_MAGIC_64 = 0xCAFEBABF, big-endian)
    let fat_magic = [head[0], head[1], head[2], head[3]];
    let nfat_arch = u32::from_be_bytes([head[4], head[5], head[6], head[7]]);
    if nfat_arch == 0 || nfat_arch > 32 {
        return false;
    }
    let slice_offset = match fat_magic {
        [0xca, 0xfe, 0xba, 0xbe] if read >= 20 => {
            u64::from(u32::from_be_bytes([head[16], head[17], head[18], head[19]]))
        }
        [0xca, 0xfe, 0xba, 0xbf] if read >= 24 => u64::from_be_bytes([
            head[16], head[17], head[18], head[19], head[20], head[21], head[22], head[23],
        ]),
        _ => return false,
    };
    if file.seek(SeekFrom::Start(slice_offset)).is_err() {
        return false;
    }
    let mut slice_hdr = [0u8; 16];
    if file.read_exact(&mut slice_hdr).is_err() {
        return false;
    }
    macho_header_is_shared_library(&slice_hdr).unwrap_or(false)
}

/// Discover direct nested `.app` bundles under standard macOS wrapper subdirectories
/// (`Contents/Helpers/*.app`, `Contents/Applications/*.app`).
pub fn find_nested_app_bundles(bundle_root: &Path) -> Vec<PathBuf> {
    let Ok(canonical_root) = bundle_root.canonicalize() else {
        return Vec::new();
    };
    let mut nested = Vec::new();
    for subdir in ["Contents/Helpers", "Contents/Applications"] {
        let dir = canonical_root.join(subdir);
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        let mut children: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        children.sort();
        for path in children {
            if path.is_symlink() || !path.is_dir() {
                continue;
            }
            if path.extension().and_then(|s| s.to_str()) != Some("app") {
                continue;
            }
            if !(path.join("Contents/Info.plist").is_file() || path.join("Contents/MacOS").is_dir())
            {
                continue;
            }
            if let Ok(canon) = path.canonicalize()
                && canon.starts_with(&canonical_root)
                && canon != canonical_root
                && !nested.iter().any(|existing| existing == &canon)
            {
                nested.push(canon);
            }
        }
    }
    nested.sort();
    nested.dedup();
    nested
}

fn is_macos_auxiliary_binary(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    lower.contains("crashpad")
        || lower.contains("updater")
        || lower.ends_with("_helper")
        || lower.ends_with("-helper")
        || lower == "qtwebengineprocess"
        || lower == "jcef_helper"
        || lower == "plugin-container"
}

fn resolve_bundle_core(app: &Path) -> Result<(PathBuf, PathBuf)> {
    if !cfg!(target_os = "macos") {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "macOS bundle metadata inspection supports macOS only",
        ));
    }
    let canonical = app.canonicalize()?;
    if canonical.is_file()
        && let Some(bundle_root) = find_enclosing_app_bundle(&canonical)
    {
        if !canonical.starts_with(&bundle_root) {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "bundle executable escapes bundle",
            ));
        }
        return Ok((bundle_root, canonical));
    }
    if canonical.extension().and_then(|s| s.to_str()) != Some("app") {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "expected a .app bundle or an executable inside a .app bundle",
        ));
    }
    let info_plist = canonical.join("Contents/Info.plist");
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
    let executable = canonical.join("Contents/MacOS").join(name).canonicalize()?;
    if !executable.starts_with(&canonical) || !executable.is_file() {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "bundle executable escapes bundle or is missing",
        ));
    }
    Ok((canonical, executable))
}

/// Fast executable resolution for L1 fingerprint checks (1 `plutil` call for `.app`,
/// zero `plutil` calls for explicit sub-executables inside `.app`).
pub fn resolve_executable(app: &Path) -> Result<PathBuf> {
    Ok(resolve_bundle_core(app)?.1)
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

fn is_interesting_nested_framework(dir_name: &str) -> bool {
    let lower = dir_name.to_ascii_lowercase();
    lower == "electron framework.framework"
        || lower == "nwjs framework.framework"
        || lower == "chromium embedded framework.framework"
        || (lower.starts_with("qt")
            && lower.contains("webenginecore")
            && lower.ends_with(".framework"))
}

fn is_interesting_nested_file(file_name: &str) -> bool {
    let lower = file_name.to_ascii_lowercase();
    lower == "xul"
        || lower == "jcef_helper"
        || (lower.starts_with("libqt")
            && lower.contains("webenginecore")
            && lower.ends_with(".dylib"))
        || (lower.starts_with("libcef") && lower.ends_with(".dylib"))
        || (lower.starts_with("libjcef") && lower.ends_with(".dylib"))
        || lower == "qtwebenginecore"
        || lower == "qt6webenginecore"
        || lower == "qt5webenginecore"
}

fn scan_nested_engine_components(
    app: &Path,
    framework_details: &mut Vec<FrameworkInfo>,
) -> Vec<PathBuf> {
    let roots = [
        app.join("Contents/Frameworks"),
        app.join("Contents/Resources"),
        app.join("Contents/PlugIns"),
        app.join("Contents/jbr"),
        app.join("Contents/Home"),
    ];
    let mut nested = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> = roots
        .into_iter()
        .filter(|r| r.is_dir())
        .map(|r| (r, 0))
        .collect();

    const MAX_DEPTH: usize = 6;
    const MAX_NESTED: usize = 128;

    while let Some((dir, depth)) = stack.pop() {
        if nested.len() >= MAX_NESTED {
            break;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut children: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        children.sort();
        for path in children {
            if nested.len() >= MAX_NESTED {
                break;
            }
            if path.is_symlink() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if path.is_dir() {
                if name.ends_with(".framework") {
                    if is_interesting_nested_framework(name) {
                        let fw = inspect_framework(app, &path, name.to_owned());
                        if let Some(ref exe) = fw.executable
                            && !nested.iter().any(|p| p == exe)
                        {
                            nested.push(exe.clone());
                        }
                        let already = framework_details.iter().any(|existing| {
                            existing.dir_name == fw.dir_name && existing.executable == fw.executable
                        });
                        if !already {
                            framework_details.push(fw);
                        }
                    }
                    // Don't recurse inside already-inspected `.framework` internals except for Qt/JCEF sub-bundles.
                    continue;
                }
                if depth < MAX_DEPTH {
                    stack.push((path, depth + 1));
                }
            } else if is_interesting_nested_file(name)
                && let Ok(canon) = path.canonicalize()
                && canon.starts_with(app)
                && !nested.iter().any(|p| p == &canon)
            {
                nested.push(canon);
            }
        }
    }
    nested.sort();
    nested.dedup();
    nested
}

fn collect_alternate_executables(app: &Path, primary: &Path) -> Vec<PathBuf> {
    let macos_dir = app.join("Contents/MacOS");
    let Ok(entries) = fs::read_dir(macos_dir) else {
        return Vec::new();
    };
    let mut alts = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_symlink()
            || !is_macos_executable_file(&path)
            || is_macos_auxiliary_binary(&path)
            || is_macos_shared_library(&path)
        {
            continue;
        }
        if let Ok(canon) = path.canonicalize()
            && canon != primary
            && canon.starts_with(app)
            && !alts.iter().any(|p| p == &canon)
        {
            alts.push(canon);
        }
    }
    alts.sort();
    alts
}

pub fn inspect_app(app: &Path) -> Result<ApplicationInfo> {
    let (app, executable) = resolve_bundle_core(app)?;
    let dir = app.join("Contents/Frameworks");
    let mut framework_details = Vec::new();
    if dir.exists() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                let dir_name = entry.file_name().to_string_lossy().into_owned();
                if dir_name.ends_with(".framework") {
                    framework_details.push(inspect_framework(&app, &path, dir_name));
                }
            }
        }
    }
    let nested_components = scan_nested_engine_components(&app, &mut framework_details);
    let alternate_executables = collect_alternate_executables(&app, &executable);
    let resources_dir = app.join("Contents/Resources");
    let linked_libraries = inspect_linked_libraries(&executable);
    let codesign = inspect_codesign(&app);

    Ok(ApplicationInfo {
        bundle_path: app,
        executable,
        alternate_executables,
        framework_details,
        nested_components,
        resources_dir,
        linked_libraries,
        codesign,
    })
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn resolves_sub_executable_alternate_bins_and_nested_qt_or_jcef_components() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("injectra-mac-bundle-{nanos}"));
        let app = root.join("Suite.app");
        let macos = app.join("Contents/MacOS");
        let nested_qt = app.join("Contents/Resources/lib/PyQt6/Qt6/lib/QtWebEngineCore.framework");
        let nested_jcef = app.join("Contents/jbr/Contents/Home/lib");
        fs::create_dir_all(&macos).unwrap();
        fs::create_dir_all(nested_qt.join("Resources")).unwrap();
        fs::create_dir_all(&nested_jcef).unwrap();

        fs::write(
            app.join("Contents/Info.plist"),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleExecutable</key><string>main-suite</string></dict></plist>"#,
        )
        .unwrap();
        fs::write(
            nested_qt.join("Resources/Info.plist"),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleIdentifier</key><string>org.qt-project.QtWebEngineCore</string><key>CFBundleExecutable</key><string>QtWebEngineCore</string></dict></plist>"#,
        )
        .unwrap();
        fs::write(nested_qt.join("QtWebEngineCore"), b"stub").unwrap();
        fs::write(nested_jcef.join("libjcef.dylib"), b"stub").unwrap();

        for name in ["main-suite", "ebook-viewer", "crashpad_handler"] {
            let p = macos.join(name);
            fs::write(&p, b"#!/bin/sh\n").unwrap();
            let mut perms = fs::metadata(&p).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&p, perms).unwrap();
        }

        // Passing sub-executable directly ascends to Suite.app while preserving ebook-viewer as executable.
        let sub_path = macos.join("ebook-viewer");
        assert_eq!(
            find_enclosing_app_bundle(&sub_path)
                .unwrap()
                .canonicalize()
                .unwrap(),
            app.canonicalize().unwrap()
        );
        let info = inspect_app(&sub_path).unwrap();
        assert_eq!(info.bundle_path, app.canonicalize().unwrap());
        assert_eq!(info.executable, sub_path.canonicalize().unwrap());
        assert_eq!(
            info.alternate_executables,
            vec![macos.join("main-suite").canonicalize().unwrap()]
        );
        assert!(
            info.framework_details
                .iter()
                .any(|f| f.dir_name == "QtWebEngineCore.framework")
        );
        assert!(
            info.nested_components
                .iter()
                .any(|p| p.file_name().and_then(|s| s.to_str()) == Some("libjcef.dylib"))
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn filters_shared_libraries_from_alternates_and_finds_nested_helper_apps() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("injectra-mac-dylib-nested-{nanos}"));
        let app = root.join("Outer.app");
        let macos = app.join("Contents/MacOS");
        let helper_app = app.join("Contents/Helpers/Inner Browser.app");
        let helper_macos = helper_app.join("Contents/MacOS");
        fs::create_dir_all(&macos).unwrap();
        fs::create_dir_all(&helper_macos).unwrap();

        fs::write(
            app.join("Contents/Info.plist"),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleExecutable</key><string>Outer</string></dict></plist>"#,
        )
        .unwrap();
        fs::write(
            helper_app.join("Contents/Info.plist"),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleExecutable</key><string>Inner Browser</string></dict></plist>"#,
        )
        .unwrap();

        // Synthetic 64-bit Mach-O MH_EXECUTE (filetype=2) and MH_DYLIB (filetype=6) headers.
        let mut mh_exec = [0u8; 32];
        mh_exec[0..4].copy_from_slice(&[0xcf, 0xfa, 0xed, 0xfe]);
        mh_exec[12..16].copy_from_slice(&2u32.to_le_bytes());

        let mut mh_dylib = [0u8; 32];
        mh_dylib[0..4].copy_from_slice(&[0xcf, 0xfa, 0xed, 0xfe]);
        mh_dylib[12..16].copy_from_slice(&6u32.to_le_bytes());

        // Universal Fat Mach-O wrapping a single MH_DYLIB slice at offset 32.
        let mut fat_dylib = vec![0u8; 64];
        fat_dylib[0..4].copy_from_slice(&[0xca, 0xfe, 0xba, 0xbe]);
        fat_dylib[4..8].copy_from_slice(&1u32.to_be_bytes());
        fat_dylib[16..20].copy_from_slice(&32u32.to_be_bytes());
        fat_dylib[32..64].copy_from_slice(&mh_dylib);

        for (name, bytes) in [
            ("Outer", mh_exec.as_slice()),
            ("real-tool", mh_exec.as_slice()),
            ("libfoo.dylib", mh_dylib.as_slice()),
            ("XUL", fat_dylib.as_slice()),
        ] {
            let p = macos.join(name);
            fs::write(&p, bytes).unwrap();
            let mut perms = fs::metadata(&p).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&p, perms).unwrap();
        }
        let helper_exe = helper_macos.join("Inner Browser");
        fs::write(&helper_exe, mh_exec).unwrap();
        let mut perms = fs::metadata(&helper_exe).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&helper_exe, perms).unwrap();

        let info = inspect_app(&app).unwrap();
        assert_eq!(
            info.alternate_executables,
            vec![macos.join("real-tool").canonicalize().unwrap()]
        );

        let nested = find_nested_app_bundles(&info.bundle_path);
        assert_eq!(nested, vec![helper_app.canonicalize().unwrap()]);

        let _ = fs::remove_dir_all(&root);
    }
}
