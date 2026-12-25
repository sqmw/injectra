//! Host-agnostic Windows directory discovery, unprivileged NTFS junction copy, and PE checks.
#![cfg_attr(not(windows), allow(dead_code))]

use crate::rpc::{NodeTool, run_node_op};
use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_windows::{is_auxiliary_exe_path, is_staged_replacement_exe};
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub(crate) const WINDOWS_PACKAGING_ID: &str = "windows-dir";
pub(crate) const WINDOWS_SIGNING_POLICY: &str = "Windows derived copy with PE INTEGRITY/ELECTRONASAR update when present; Authenticode signature on mutated binaries is not preserved";
pub(crate) const WIN_SKIP_TOP: &[&str] = &[
    "Files",
    "User Data",
    "userdata",
    "Crashpad",
    "Cache",
    "logs",
];

#[derive(Clone, Debug)]
pub(crate) struct DiscoveredPackage {
    pub(crate) layout: &'static str,
    pub(crate) base: PathBuf,
    pub(crate) package_root: String,
}

#[derive(Debug, Deserialize)]
struct CopyTreeResponse {
    excluded: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct PeUpdateRecord {
    pub(crate) binary: PathBuf,
    pub(crate) updates: usize,
}

#[derive(Debug, Deserialize)]
struct PeUpdateResponse {
    updated: Vec<PeUpdateRecord>,
}

fn rel_posix(root: &Path, path: &Path) -> Result<String> {
    let rel = path.strip_prefix(root).map_err(|_| {
        Error::prepare(
            ErrorKind::Unsupported,
            "Unsupported: path escapes target root",
        )
    })?;
    let mut parts = Vec::new();
    for c in rel.components() {
        parts.push(c.as_os_str().to_string_lossy().into_owned());
    }
    Ok(parts.join("/"))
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

pub(crate) fn find_windows_packages(root_dir: &Path) -> Result<Vec<DiscoveredPackage>> {
    let mut found = Vec::new();
    fn walk(
        root_dir: &Path,
        dir: &Path,
        depth: usize,
        found: &mut Vec<DiscoveredPackage>,
    ) -> Result<()> {
        let Ok(entries) = fs::read_dir(dir) else {
            return Ok(());
        };
        for ent in entries.flatten() {
            let Ok(ft) = ent.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            let name = ent.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            if depth == 0 && WIN_SKIP_TOP.contains(&name_str) {
                continue;
            }
            let full = ent.path();
            if ft.is_file() && name_str == "app.asar" {
                found.push(DiscoveredPackage {
                    layout: "asar",
                    package_root: rel_posix(root_dir, &full)?,
                    base: full,
                });
            } else if ft.is_dir() && name_str == "app" && full.join("package.json").is_file() {
                found.push(DiscoveredPackage {
                    layout: "directory",
                    package_root: rel_posix(root_dir, &full)?,
                    base: full,
                });
            } else if ft.is_dir() && depth < 3 {
                walk(root_dir, &full, depth + 1, found)?;
            }
        }
        Ok(())
    }
    walk(root_dir, root_dir, 0, &mut found)?;
    Ok(found)
}

/// Select the primary Electron package directory, matching `platform-windows/src/layout.rs`
/// version ranking while rejecting ambiguous `app.asar` + `app/` inside the same `resources` dir.
pub(crate) fn select_windows_package(
    packages: Vec<DiscoveredPackage>,
) -> Result<DiscoveredPackage> {
    if packages.is_empty() {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Unsupported: expected app.asar or directory package under Windows target",
        ));
    }
    let mut by_resources: BTreeMap<PathBuf, Vec<DiscoveredPackage>> = BTreeMap::new();
    for pkg in packages {
        let res_dir = pkg.base.parent().map(Path::to_path_buf).unwrap_or_default();
        by_resources.entry(res_dir).or_default().push(pkg);
    }
    let mut candidates = Vec::new();
    for (res_dir, mut list) in by_resources {
        if list.len() > 1 {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "Unsupported: ambiguous app.asar and directory package in the same resources directory",
            ));
        }
        let key = res_dir.parent().map(version_sort_key).unwrap_or_default();
        candidates.push((key, res_dir, list.remove(0)));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    Ok(candidates.remove(0).2)
}

pub(crate) fn select_windows_exe(
    root_dir: &Path,
    component_dir: &Path,
    explicit_exe: Option<&Path>,
) -> Result<PathBuf> {
    if let Some(exe) = explicit_exe {
        return Ok(exe.to_path_buf());
    }
    let root_stem = root_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let mut ranked = Vec::new();
    for (dir_idx, dir) in [component_dir, root_dir].iter().enumerate() {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        let dir_files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        for full in &dir_files {
            if !full.is_file()
                || !full
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
            {
                continue;
            }
            if is_auxiliary_exe_path(full) || is_staged_replacement_exe(full, &dir_files) {
                continue;
            }
            let name = full
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let stem = full
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            let size = fs::metadata(full).map(|m| m.len()).unwrap_or(0);
            ranked.push((
                u8::from(stem == root_stem),
                u8::from(dir_idx == 0),
                size,
                name,
                full.clone(),
            ));
        }
    }
    ranked.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| a.3.cmp(&b.3))
    });
    if let Some(best) = ranked.into_iter().next() {
        return Ok(best.4);
    }
    for dir in [component_dir, root_dir] {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        let mut exes: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
            })
            .collect();
        exes.sort();
        if let Some(first) = exes.into_iter().next() {
            return Ok(first);
        }
    }
    Err(Error::prepare(
        ErrorKind::Unsupported,
        "Unsupported: no Windows host executable found",
    ))
}

/// Pure-Rust PE `INTEGRITY/ELECTRONASAR` scan (zero `resedit` load during probe/plan).
pub(crate) fn find_pe_integrity_binaries(executable: &Path, component_dir: &Path) -> Vec<PathBuf> {
    let mut targets = Vec::new();
    if injectra_platform_windows::pe::inspect_pe(executable)
        .is_some_and(|s| !s.asar_integrity.is_empty())
    {
        targets.push(executable.to_path_buf());
    }
    if let Ok(entries) = fs::read_dir(component_dir) {
        let mut siblings: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p != executable
                    && p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                        e.eq_ignore_ascii_case("exe") || e.eq_ignore_ascii_case("dll")
                    })
            })
            .collect();
        siblings.sort();
        for candidate in siblings.into_iter().take(32) {
            if injectra_platform_windows::pe::inspect_pe(&candidate)
                .is_some_and(|s| !s.asar_integrity.is_empty())
            {
                targets.push(candidate);
            }
        }
    }
    targets
}

pub(crate) fn copy_windows_tree(
    source: &Path,
    destination: &Path,
    package_root: &str,
) -> Result<Vec<String>> {
    let resp: CopyTreeResponse = run_node_op(
        NodeTool::None,
        json!({
            "operation": "copy-tree",
            "source": source,
            "destination": destination,
            "skip_top": WIN_SKIP_TOP,
            "package_root": package_root,
        }),
    )?;
    Ok(resp.excluded)
}

pub(crate) fn update_pe_integrity_binaries(
    owned_root: &Path,
    archive: &Path,
    binaries: &[PathBuf],
    before_hash: &str,
    after_hash: &str,
) -> Result<Vec<PeUpdateRecord>> {
    if binaries.is_empty() {
        return Ok(Vec::new());
    }
    let resp: PeUpdateResponse = run_node_op(
        NodeTool::Resedit,
        json!({
            "operation": "update-pe-integrity",
            "owned_root": owned_root,
            "archive": archive,
            "binaries": binaries,
            "before": before_hash,
            "after": after_hash,
        }),
    )?;
    Ok(resp.updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_windows_package_ranks_multi_version_and_rejects_same_dir_ambiguity() {
        let packages = vec![
            DiscoveredPackage {
                layout: "asar",
                base: PathBuf::from("/root/app-1.16.0/resources/app.asar"),
                package_root: "app-1.16.0/resources/app.asar".into(),
            },
            DiscoveredPackage {
                layout: "asar",
                base: PathBuf::from("/root/app-1.17.2/resources/app.asar"),
                package_root: "app-1.17.2/resources/app.asar".into(),
            },
        ];
        let picked = select_windows_package(packages).unwrap();
        assert_eq!(picked.package_root, "app-1.17.2/resources/app.asar");

        let ambiguous = vec![
            DiscoveredPackage {
                layout: "asar",
                base: PathBuf::from("/root/resources/app.asar"),
                package_root: "resources/app.asar".into(),
            },
            DiscoveredPackage {
                layout: "directory",
                base: PathBuf::from("/root/resources/app"),
                package_root: "resources/app".into(),
            },
        ];
        assert_eq!(
            select_windows_package(ambiguous).unwrap_err().kind,
            ErrorKind::Unsupported
        );
    }
}
