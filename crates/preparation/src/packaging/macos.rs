//! Host-agnostic macOS `.app` bundle inspection, sealed pure-Rust copy, and ad-hoc finalize.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use crate::{invalid, rpc::run_macos_platform, workspace::ensure_writable};
use injectra_core::{Error, ErrorKind, Result};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

pub(crate) const MACOS_PACKAGING_ID: &str = "macos-app";
pub(crate) const MACOS_SIGNING_POLICY: &str =
    "local ad-hoc with local-library entitlement; existing runtime and ASAR/fuses retained";

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct MacOsBundleInfo {
    #[serde(rename = "CFBundleExecutable")]
    pub(crate) executable: String,
    #[serde(rename = "CFBundleIdentifier", default)]
    pub(crate) bundle_id: String,
    #[serde(rename = "CFBundleShortVersionString", default)]
    pub(crate) version: String,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct MacOsDescription {
    pub(crate) info: MacOsBundleInfo,
    pub(crate) sandboxed: bool,
    pub(crate) sealed: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct MacOsFinalizeResult {
    #[serde(default)]
    pub(crate) signed_nested: Vec<String>,
    #[serde(default)]
    pub(crate) signature_valid: bool,
}

pub(crate) fn describe_bundle(app: &Path) -> Result<MacOsDescription> {
    run_macos_platform("describe", app, None)
}

pub(crate) fn finalize_bundle(
    dest: &Path,
    plist_updates: &BTreeMap<String, Value>,
    sign_nested_apps: bool,
    extra_sign_paths: &[String],
) -> Result<MacOsFinalizeResult> {
    let payload = json!({
        "plist_updates": plist_updates,
        "sign_nested_apps": sign_nested_apps,
        "extra_sign_paths": extra_sign_paths,
    });
    run_macos_platform("finalize", dest, Some(&payload))
}

fn rel_posix(base: &Path, path: &Path) -> Result<String> {
    let rel = path
        .strip_prefix(base)
        .map_err(|_| invalid("Path escapes bundle root"))?;
    let mut parts = Vec::new();
    for comp in rel.components() {
        parts.push(comp.as_os_str().to_string_lossy().into_owned());
    }
    Ok(parts.join("/"))
}

/// Copy only sealed resources from `source` to `dest` in pure Rust using O(1) prefix lookup,
/// preserving symlinks verbatim after verifying every link stays inside `source`.
pub(crate) fn copy_sealed_bundle(
    source: &Path,
    dest: &Path,
    description: &MacOsDescription,
) -> Result<Vec<String>> {
    if dest.exists() {
        return Err(invalid("Destination already exists"));
    }
    let canonical_source = fs::canonicalize(source)?;
    let mut allowed = HashSet::with_capacity(description.sealed.len() + 8);
    for rel in &description.sealed {
        allowed.insert(format!("Contents/{rel}"));
    }
    for rel in [
        "Contents/Info.plist".to_owned(),
        "Contents/_CodeSignature/CodeResources".to_owned(),
        "Contents/PkgInfo".to_owned(),
        format!("Contents/MacOS/{}", description.info.executable),
    ] {
        allowed.insert(rel);
    }

    // Precompute every ancestor directory of allowed entries for O(1) directory filtering.
    let mut allowed_dirs = HashSet::with_capacity(allowed.len());
    for entry in &allowed {
        let mut cursor = entry.as_str();
        while let Some((parent, _)) = cursor.rsplit_once('/') {
            if !allowed_dirs.insert(parent.to_owned()) {
                break;
            }
            cursor = parent;
        }
    }

    let mut excluded = Vec::new();
    fs::create_dir_all(dest)?;
    copy_dir_filtered(
        &canonical_source,
        &canonical_source,
        dest,
        &allowed,
        &allowed_dirs,
        &mut excluded,
    )?;
    excluded.sort();
    Ok(excluded)
}

fn should_include(rel: &str, allowed: &HashSet<String>, allowed_dirs: &HashSet<String>) -> bool {
    rel.is_empty()
        || allowed.contains(rel)
        || allowed_dirs.contains(rel)
        || rel.starts_with("Contents/_CodeSignature/")
        || rel == "Contents/_CodeSignature"
}

fn copy_dir_filtered(
    source_root: &Path,
    src_dir: &Path,
    dst_dir: &Path,
    allowed: &HashSet<String>,
    allowed_dirs: &HashSet<String>,
    excluded: &mut Vec<String>,
) -> Result<()> {
    let mut entries: Vec<PathBuf> = fs::read_dir(src_dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();

    for from in entries {
        let rel = rel_posix(source_root, &from)?;
        if !should_include(&rel, allowed, allowed_dirs) {
            excluded.push(rel);
            continue;
        }
        let meta = fs::symlink_metadata(&from)?;
        let to = dst_dir.join(from.file_name().ok_or("Missing file name")?);
        if meta.file_type().is_symlink() {
            let resolved = fs::canonicalize(&from).map_err(|_| {
                Error::prepare(
                    ErrorKind::Unsupported,
                    "Unsupported: dangling source symlink in application",
                )
            })?;
            if !resolved.starts_with(source_root) {
                return Err(Error::prepare(
                    ErrorKind::Unsupported,
                    "Unsupported: source symlink escapes application",
                ));
            }
            #[cfg(unix)]
            {
                let target = fs::read_link(&from)?;
                std::os::unix::fs::symlink(&target, &to)?;
            }
            #[cfg(not(unix))]
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "macOS bundle copy requires Unix symlinks",
            ));
        } else if meta.is_dir() {
            fs::create_dir_all(&to)?;
            copy_dir_filtered(source_root, &from, &to, allowed, allowed_dirs, excluded)?;
        } else if meta.is_file() {
            fs::copy(&from, &to)?;
            ensure_writable(&to)?;
        }
    }
    Ok(())
}
