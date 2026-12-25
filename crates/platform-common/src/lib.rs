//! Shared platform-agnostic process, executable, and path normalization contracts.
use injectra_core::Result;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningProcess {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub executable: PathBuf,
    pub command_line: String,
}

/// Port for read-only process and loaded module enumeration across host OS implementations.
pub trait ProcessEnumerator: Send + Sync {
    fn list_running_processes(&self) -> Result<Vec<RunningProcess>>;
    fn list_loaded_modules(&self, pid: u32) -> Result<Vec<PathBuf>>;
}

/// Lightweight port for resolving an application bundle or layout's main executable
/// without triggering expensive full metadata or codesign scans.
pub trait ExecutableResolver: Send + Sync {
    fn resolve_executable(&self, app_path: &Path) -> Result<PathBuf>;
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

/// Normalized comparison key for filesystem paths (case-insensitive & slash-normalized on Windows).
pub fn path_key(path: &Path) -> String {
    let normalized = normalize_canonical_path(path).unwrap_or_else(|_| path.to_path_buf());
    let text = normalized.to_string_lossy();
    if cfg!(windows) {
        text.replace('\\', "/").to_ascii_lowercase()
    } else {
        text.into_owned()
    }
}

pub fn paths_equal(a: &Path, b: &Path) -> bool {
    let left = normalize_canonical_path(a).unwrap_or_else(|_| a.to_path_buf());
    let right = normalize_canonical_path(b).unwrap_or_else(|_| b.to_path_buf());
    if cfg!(windows) {
        left.to_string_lossy()
            .eq_ignore_ascii_case(&right.to_string_lossy())
    } else {
        left == right
    }
}

pub fn path_starts_with(child: &Path, parent: &Path) -> bool {
    let c = normalize_canonical_path(child).unwrap_or_else(|_| child.to_path_buf());
    let p = normalize_canonical_path(parent).unwrap_or_else(|_| parent.to_path_buf());
    if !cfg!(windows) {
        return c.starts_with(&p);
    }
    let cs = c.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
    let ps = p
        .to_string_lossy()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_ascii_lowercase();
    cs == ps || cs.starts_with(&format!("{ps}/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_helpers_compare_canonical_and_containment_safely() {
        let root =
            std::env::temp_dir().join(format!("injectra-platform-common-{}", std::process::id()));
        let child = root.join("sub");
        let sibling = root.join("sub2");
        fs::create_dir_all(&child).unwrap();
        fs::create_dir_all(&sibling).unwrap();

        assert!(paths_equal(&child, &root.join("sub")));
        assert!(path_starts_with(&child, &root));
        assert!(!path_starts_with(&sibling, &child));

        let _ = fs::remove_dir_all(&root);
    }
}
