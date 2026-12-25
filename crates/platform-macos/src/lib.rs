//! macOS application metadata and read-only process/library enumeration.
mod bundle;
mod codesign;
mod macho;
mod process;

pub use bundle::{
    ApplicationInfo, FrameworkInfo, find_enclosing_app_bundle, find_nested_app_bundles,
    inspect_app, is_finder_alias_file, resolve_executable,
};
pub use codesign::CodeSignSummary;
pub use injectra_platform_common::{ExecutableResolver, ProcessEnumerator, RunningProcess};
pub use process::{
    list_process_listening_loopback_ports, list_process_mapped_files,
    list_process_mapped_files_result, list_running_processes,
};

use injectra_core::Result;
use std::path::{Path, PathBuf};

/// Concrete macOS implementation of the platform-common process and executable ports.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacOsPlatform;

impl ProcessEnumerator for MacOsPlatform {
    fn list_running_processes(&self) -> Result<Vec<RunningProcess>> {
        list_running_processes()
    }

    fn list_loaded_modules(&self, pid: u32) -> Result<Vec<PathBuf>> {
        list_process_mapped_files_result(pid)
    }
}

impl ExecutableResolver for MacOsPlatform {
    fn resolve_executable(&self, app_path: &Path) -> Result<PathBuf> {
        resolve_executable(app_path)
    }
}
