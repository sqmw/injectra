//! Windows application layout, PE metadata, and read-only process/module enumeration.
mod layout;
pub mod pe;
mod process;
mod v8;

pub use injectra_platform_common::{
    ExecutableResolver, ProcessEnumerator, RunningProcess, normalize_canonical_path,
};
pub use layout::{
    WindowsAppLayout, inspect_layout, is_auxiliary_exe_path, is_staged_replacement_exe,
};
pub use process::{
    list_process_listening_loopback_ports, list_process_modules, list_running_processes,
};
pub use v8::{find_v8_modules, find_v8_modules_in_layout};

use injectra_core::Result;
use std::path::{Path, PathBuf};

/// Concrete Windows implementation of the platform-common process and executable ports.
#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsPlatform;

impl ProcessEnumerator for WindowsPlatform {
    fn list_running_processes(&self) -> Result<Vec<RunningProcess>> {
        list_running_processes()
    }

    fn list_loaded_modules(&self, pid: u32) -> Result<Vec<PathBuf>> {
        list_process_modules(pid)
    }
}

impl ExecutableResolver for WindowsPlatform {
    fn resolve_executable(&self, app_path: &Path) -> Result<PathBuf> {
        Ok(inspect_layout(app_path)?.executable)
    }
}
