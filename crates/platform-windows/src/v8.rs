use crate::{
    layout::{
        WindowsAppLayout, file_size_or_zero, inspect_layout, is_pe_extension, version_path_key,
    },
    pe::inspect_pe,
};
use injectra_core::Result;
use injectra_platform_common::normalize_canonical_path;
use std::path::{Path, PathBuf};

/// Reuse already-collected PE files in `layout.component_files` to find MSVC V8-exporting modules
/// without re-crawling the directory tree.
pub fn find_v8_modules_in_layout(layout: &WindowsAppLayout) -> Vec<PathBuf> {
    let mut candidates: Vec<(bool, bool, Vec<u64>, u64, PathBuf)> = Vec::new();
    for path in layout.component_files.iter().filter(|p| is_pe_extension(p)) {
        let is_exe = path == &layout.executable;
        let in_comp = path.parent() == Some(layout.component_dir.as_path());
        let size = file_size_or_zero(path);
        if !is_exe && size < 64 {
            continue;
        }
        candidates.push((is_exe, in_comp, version_path_key(path), size, path.clone()));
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
    out
}

pub fn find_v8_modules(target_path: &Path) -> Result<Vec<PathBuf>> {
    let layout = inspect_layout(target_path)?;
    Ok(find_v8_modules_in_layout(&layout))
}
