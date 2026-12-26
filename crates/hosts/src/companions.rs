//! Files that affect host classification. Rebuild the set from the current
//! layout; cached paths are data and are never opened.
use crate::asar_probe::probe_electron_package;
use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_macos::ApplicationInfo;
use injectra_platform_windows::WindowsAppLayout;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompanionSentinel {
    executable: PathBuf,
    inputs: Vec<FileStamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    directory_entry_kind: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileStamp {
    path: PathBuf,
    size_bytes: u64,
    modified_unix_secs: u64,
    modified_nanos: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    manifest_sha256: Option<String>,
}

fn relative(root: &Path, path: &Path) -> Result<PathBuf> {
    path.strip_prefix(root).map(Path::to_path_buf).map_err(|_| {
        Error::prepare(
            ErrorKind::InvalidInput,
            "Host component outside the inspected layout",
        )
    })
}

fn collect(
    root: &Path,
    executable: &Path,
    resources: Option<&Path>,
    mut files: Vec<PathBuf>,
) -> Result<CompanionSentinel> {
    let mut directory_entry_kind = None;
    if let Some(dir) = resources {
        let archive = dir.join("app.asar");
        let manifest = dir.join("app/package.json");
        let packed = archive.try_exists()?;
        if packed {
            files.push(archive);
        }
        if manifest.try_exists()? {
            files.push(manifest);
            if !packed {
                // Same entry category survives ordinary JS edits. Reuse the
                // bounded probe to catch missing or reclassified entry files.
                directory_entry_kind = Some(probe_electron_package(dir).entry_kind.to_owned());
            }
        }
    }
    files.sort();
    files.dedup();
    let mut inputs = Vec::with_capacity(files.len());
    for file in files {
        let meta = fs::metadata(&file)?;
        if !meta.is_file() {
            return Err(Error::prepare(
                ErrorKind::Io,
                "Expected a regular host component",
            ));
        }
        let modified = meta.modified()?.duration_since(UNIX_EPOCH).map_err(|_| {
            Error::prepare(ErrorKind::Io, "Unavailable component modification time")
        })?;
        // Only the small unpacked manifest needs content evidence for
        // equal-length edits within a coarse filesystem timestamp.
        let manifest_sha256 = if file.ends_with("app/package.json") {
            let mut hasher = Sha256::new();
            let mut limited = fs::File::open(&file)?.take(16 * 1024 * 1024 + 1);
            let mut buf = [0u8; 64 * 1024];
            let mut read = 0u64;
            loop {
                let n = limited.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buf[..n]);
                read += n as u64;
            }
            if read > 16 * 1024 * 1024 || read != meta.len() {
                return Err(Error::prepare(
                    ErrorKind::Io,
                    "Unstable or oversized package manifest",
                ));
            }
            Some(crate::fingerprint::hex_lower(&hasher.finalize()))
        } else {
            None
        };
        inputs.push(FileStamp {
            path: relative(root, &file)?,
            size_bytes: meta.len(),
            modified_unix_secs: modified.as_secs(),
            modified_nanos: modified.subsec_nanos(),
            manifest_sha256,
        });
    }
    Ok(CompanionSentinel {
        executable: relative(root, executable)?,
        inputs,
        directory_entry_kind,
    })
}

pub(crate) fn macos(info: &ApplicationInfo) -> Result<CompanionSentinel> {
    macos_within(&info.bundle_path, info)
}

pub(crate) fn macos_nested(
    outer_root: &Path,
    nested: &ApplicationInfo,
) -> Result<CompanionSentinel> {
    macos_within(outer_root, nested)
}

fn macos_within(root: &Path, info: &ApplicationInfo) -> Result<CompanionSentinel> {
    let mut files: Vec<_> = info
        .framework_details
        .iter()
        .filter_map(|f| f.executable.clone())
        .collect();
    for nested in &info.nested_components {
        if nested.starts_with(root) && nested.is_file() {
            files.push(nested.clone());
        }
    }
    for base in [root, info.bundle_path.as_path()] {
        for rel in ["Contents/Info.plist", "Contents/MacOS/XUL"] {
            let path = base.join(rel);
            if path.try_exists()? {
                files.push(path);
            }
        }
    }
    collect(root, &info.executable, Some(&info.resources_dir), files)
}

pub(crate) fn directory(layout: &WindowsAppLayout) -> Result<CompanionSentinel> {
    let mut files = Vec::new();
    for path in &layout.component_files {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let lower = name.to_ascii_lowercase();
        if [
            "nw.dll",
            "libnw.so",
            "libnw.dylib",
            "libcef.dll",
            "libcef.so",
            "libcef.dylib",
            "jcef.dll",
            "libjcef.so",
            "libjcef.dylib",
            "qt6webenginecore.dll",
            "qt5webenginecore.dll",
            "xul.dll",
            "libxul.so",
            "libxul.dylib",
            "webview2loader.dll",
            "chrome.dll",
        ]
        .iter()
        .any(|f| lower == *f)
            || lower.starts_with("libqt6webenginecore.so")
            || lower.starts_with("libqt5webenginecore.so")
            || crate::inspect::evidence::is_sibling_primary_exe(path, layout)
        {
            files.push(path.clone());
        }
    }
    files.extend(component_candidates(layout));
    collect(
        &layout.root_dir,
        &layout.executable,
        layout.resources_dirs.first().map(PathBuf::as_path),
        files,
    )
}

/// Keep the candidate set identical for the structural scan and L1.
pub(crate) fn component_candidates(layout: &WindowsAppLayout) -> Vec<PathBuf> {
    let mut libs: Vec<_> = layout
        .component_files
        .iter()
        .filter(|p| {
            p.extension().is_some_and(|e| {
                e.eq_ignore_ascii_case("dll")
                    || e.eq_ignore_ascii_case("dylib")
                    || e.eq_ignore_ascii_case("so")
            })
        })
        .filter_map(|p| {
            let len = fs::metadata(p).ok()?.len();
            (len >= 64 * 1024).then_some((len, p))
        })
        .collect();
    libs.sort_by_key(|v| std::cmp::Reverse(v.0));
    libs.into_iter().take(12).map(|(_, p)| p.clone()).collect()
}
