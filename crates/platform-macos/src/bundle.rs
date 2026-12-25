use crate::{
    codesign::{CodeSignSummary, inspect_codesign},
    macho::inspect_linked_libraries,
};
use injectra_core::{Error, ErrorKind, Result};
use std::{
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

fn resolve_bundle_core(app: &Path) -> Result<(PathBuf, PathBuf)> {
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
    Ok((app, executable))
}

/// Fast executable resolution for L1 fingerprint checks (1 `plutil` call, no `otool`/`codesign`).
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

pub fn inspect_app(app: &Path) -> Result<ApplicationInfo> {
    let (app, executable) = resolve_bundle_core(app)?;
    let dir = app.join("Contents/Frameworks");
    let mut framework_details = Vec::new();
    if dir.exists() {
        for entry in std::fs::read_dir(dir)? {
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
    let resources_dir = app.join("Contents/Resources");
    let linked_libraries = inspect_linked_libraries(&executable);
    let codesign = inspect_codesign(&app);

    Ok(ApplicationInfo {
        bundle_path: app,
        executable,
        framework_details,
        resources_dir,
        linked_libraries,
        codesign,
    })
}
