use super::{discover_running, process::infer_app_root_from_exe};
use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_windows::pe::inspect_pe;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedWindowsV8Target {
    pub pid: u32,
    pub exe: PathBuf,
    pub module: Option<PathBuf>,
}

pub fn resolve_windows_v8_target(
    app: Option<&Path>,
    pid: Option<u32>,
    exe: Option<&Path>,
    module: Option<&Path>,
) -> Result<ResolvedWindowsV8Target> {
    if app.is_none() && pid.is_none() {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "either --app or --pid is required for attach-v8",
        ));
    }

    // Legacy explicit --pid + --exe fast path: preserve exact identity, only auto-filling module if omitted.
    if let (Some(pid_val), Some(exe_path)) = (pid, exe) {
        if pid_val == 0 {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "Target PID must be nonzero",
            ));
        }
        let exe_canon = injectra_platform_common::normalize_canonical_path(exe_path)
            .unwrap_or_else(|_| exe_path.to_path_buf());
        let resolved_module = if let Some(explicit_mod) = module {
            Some(explicit_mod.to_path_buf())
        } else if inspect_pe(&exe_canon).is_some_and(|s| s.exports_msvc_v8) {
            None
        } else {
            let root = app
                .map(Path::to_path_buf)
                .unwrap_or_else(|| infer_app_root_from_exe(&exe_canon));
            injectra_platform_windows::find_v8_modules(&root)
                .ok()
                .and_then(|mods| mods.into_iter().next())
        };
        return Ok(ResolvedWindowsV8Target {
            pid: pid_val,
            exe: exe_canon,
            module: resolved_module,
        });
    }

    let report = discover_running(app, pid)?;
    if report.main_candidates.is_empty() {
        return Err(Error::prepare(
            ErrorKind::TargetNotFound,
            format!(
                "No running main process found for {}; pass a running --pid or launch the app first (auxiliary child count: {})",
                app.map(|p| p.display().to_string())
                    .or_else(|| pid.map(|v| format!("PID {v}")))
                    .unwrap_or_default(),
                report.auxiliary_count
            ),
        ));
    }
    if report.main_candidates.len() > 1 {
        let candidates: Vec<String> = report
            .main_candidates
            .iter()
            .map(|c| format!("pid={} ({})", c.pid, c.executable.display()))
            .collect();
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            format!(
                "Multiple running main instances matched; rerun with --pid from candidates: [{}]",
                candidates.join(", ")
            ),
        ));
    }

    let candidate = &report.main_candidates[0];
    let resolved_module = if let Some(explicit_mod) = module {
        Some(explicit_mod.to_path_buf())
    } else if let Some(loaded_mod) = candidate.v8_modules.first() {
        Some(loaded_mod.clone())
    } else if let Some(disk_mod) = report.disk_v8_modules.first() {
        Some(disk_mod.clone())
    } else {
        let root = app
            .map(Path::to_path_buf)
            .unwrap_or_else(|| infer_app_root_from_exe(&candidate.executable));
        injectra_platform_windows::find_v8_modules(&root)
            .ok()
            .and_then(|mods| mods.into_iter().next())
    };

    Ok(ResolvedWindowsV8Target {
        pid: candidate.pid,
        exe: candidate.executable.clone(),
        module: resolved_module,
    })
}
