use crate::{
    args::{Backend, DataModeArg, LauncherArg, RecipeCommand, RecipeRouteArg},
    backend,
    endpoint::{ResolvedEndpoint, resolve_webview2_pid},
    output,
};
use injectra_application::{DeliverySpec, PayloadBinding, execute_bindings};
use injectra_core::{Error, ErrorKind, Result};
use injectra_frida::{LaunchSessionRequest, LauncherMode, SessionRoute, launch_session};
use injectra_hosts::{
    AcquiredSession, AcquiredSessionDescriptor, AcquisitionSpec, DataDirPolicy, HostFamily,
    HostRecipe, LoopbackAcquireRequest, acquire_managed_loopback, resolve_fast_executable,
};
use injectra_web::WebBackend;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::{SystemTime, UNIX_EPOCH},
};

fn build_data_policy(
    data_mode: DataModeArg,
    user_data_dir: Option<PathBuf>,
    allow_attach_running: bool,
) -> Result<DataDirPolicy> {
    match data_mode {
        DataModeArg::IsolatedSandbox => Ok(DataDirPolicy::IsolatedSandbox { dir: user_data_dir }),
        DataModeArg::UserProfile => {
            if user_data_dir.is_some() {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--user-data-dir is only supported with --data-mode isolated-sandbox",
                ));
            }
            Ok(DataDirPolicy::UserProfile {
                allow_attach_running,
            })
        }
    }
}

fn launcher_to_str(mode: LauncherArg) -> &'static str {
    match mode {
        LauncherArg::Direct => "direct",
        LauncherArg::LaunchServices => "launchservices",
    }
}

fn parse_frida_route(route: &str) -> Result<(SessionRoute, Backend)> {
    match route {
        "electron-gadget" => Ok((SessionRoute::ElectronGadget, Backend::ElectronGadget)),
        "webkit" => Ok((SessionRoute::Webkit, Backend::Webkit)),
        other => Err(Error::prepare(
            ErrorKind::Unsupported,
            format!("Unsupported FridaSession route: {other}"),
        )),
    }
}

fn temp_frida_session_path(route: &str) -> Result<PathBuf> {
    let base = std::env::temp_dir().join("injectra-sessions");
    fs::create_dir_all(&base)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    Ok(base.join(format!("recipe-{route}-{nanos}.session.json")))
}

fn acquire_webview2_session(
    app: &Path,
    executable: &Path,
    wait_ms: u64,
) -> Result<(AcquiredSessionDescriptor, Box<dyn WebBackend>)> {
    injectra_frida::ensure_windows_x64_supported()?;
    let (pid, resolved_exe) = resolve_webview2_pid(app, Some(executable), wait_ms)?;
    let backend = backend::create_resolved(Backend::Webview2, ResolvedEndpoint::Pid(pid))?;
    let desc = AcquiredSessionDescriptor {
        route: "webview2".into(),
        backend: "webview2".into(),
        pid: Some(pid),
        port: None,
        session_file: None,
        executable: resolved_exe,
        user_data_dir: None,
        log_file: None,
        spawned_new_process: false,
        ready: true,
    };
    Ok((desc, backend))
}

fn acquire_once(
    app: &Path,
    executable: &Path,
    host_family: HostFamily,
    engine: &str,
    acquire: &AcquisitionSpec,
) -> Result<(AcquiredSession, Box<dyn WebBackend>)> {
    match acquire {
        AcquisitionSpec::LoopbackCdp {
            data_policy,
            extra_args,
            wait_ms,
        }
        | AcquisitionSpec::GeckoBidi {
            data_policy,
            extra_args,
            wait_ms,
        } => {
            let route = acquire.route_name();
            let target_backend = if matches!(acquire, AcquisitionSpec::LoopbackCdp { .. }) {
                Backend::Cdp
            } else {
                Backend::GeckoBidi
            };
            let mut session = acquire_managed_loopback(&LoopbackAcquireRequest {
                app,
                executable,
                host_family,
                engine,
                route,
                requested_port: None,
                data_policy,
                extra_args,
                wait_ms: *wait_ms,
            })?;
            let backend = session
                .descriptor
                .port
                .ok_or_else(|| {
                    Error::prepare(ErrorKind::Connection, "Loopback session missing port")
                })
                .and_then(|port| {
                    backend::create_resolved(target_backend, ResolvedEndpoint::Port(port))
                })
                .map_err(|err| session.on_failure(err))?;
            Ok((session, backend))
        }
        AcquisitionSpec::AttachWebview2 { wait_ms } => {
            acquire_webview2_session(app, executable, *wait_ms)
                .map(|(desc, backend)| (AcquiredSession::retained(desc), backend))
        }
        AcquisitionSpec::FridaSession {
            route,
            gadget,
            launcher,
            extra_args,
        } => {
            let (parsed_route, target_backend) = parse_frida_route(route)?;
            let parsed_launcher = match launcher.as_deref() {
                Some("launchservices") => LauncherMode::LaunchServices,
                _ => LauncherMode::Direct,
            };
            let session_path = temp_frida_session_path(route)?;
            let launched = launch_session(&LaunchSessionRequest {
                app: app.to_path_buf(),
                gadget: gadget.clone(),
                arguments: extra_args.clone(),
                route: parsed_route,
                launcher: parsed_launcher,
                output: Some(session_path.clone()),
            })?;
            let pid = launched
                .get("pid")
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok());
            let backend = backend::create_resolved(
                target_backend,
                ResolvedEndpoint::Session(session_path.clone()),
            )?;
            let desc = AcquiredSessionDescriptor {
                route: route.clone(),
                backend: route.clone(),
                pid,
                port: None,
                session_file: Some(session_path),
                executable: executable.to_path_buf(),
                user_data_dir: None,
                log_file: None,
                spawned_new_process: true,
                ready: true,
            };
            let session = match (parsed_launcher, pid) {
                (LauncherMode::Direct, Some(spawned_pid)) if cfg!(unix) => {
                    AcquiredSession::owned_cleanup(
                        desc,
                        Box::new(move || terminate_unix_pid(spawned_pid)),
                    )
                }
                _ => AcquiredSession::retained(desc),
            };
            Ok((session, backend))
        }
    }
}

#[cfg(unix)]
fn terminate_unix_pid(pid: u32) -> std::io::Result<()> {
    let status = std::process::Command::new("/bin/kill")
        .args(["-TERM", &pid.to_string()])
        .status()?;
    if status.success() {
        return Ok(());
    }
    let alive = std::process::Command::new("/bin/kill")
        .args(["-0", &pid.to_string()])
        .status()?;
    if !alive.success() {
        return Ok(());
    }
    Err(std::io::Error::other(format!(
        "failed to terminate temporary process {pid}"
    )))
}

#[cfg(not(unix))]
fn terminate_unix_pid(_pid: u32) -> std::io::Result<()> {
    Ok(())
}

fn run_bindings(backend: &dyn WebBackend, bindings: &[PayloadBinding]) -> Result<Vec<Value>> {
    let needs_signal_runtime = bindings
        .iter()
        .any(|b| matches!(b.deliver, DeliverySpec::Preload { .. }));

    if !needs_signal_runtime {
        let stop = AtomicBool::new(false);
        return execute_bindings(backend, bindings, &stop);
    }

    output::with_ctrl_c_flag(|stop| execute_bindings(backend, bindings, stop))
}

struct CompileOptions {
    route: RecipeRouteArg,
    data_mode: DataModeArg,
    user_data_dir: Option<PathBuf>,
    allow_attach_running: bool,
    gadget: Option<PathBuf>,
    launcher: Option<LauncherArg>,
    wait_ms: u64,
    args: Vec<String>,
}

fn build_acquisition_spec(opts: CompileOptions) -> Result<AcquisitionSpec> {
    match opts.route {
        RecipeRouteArg::Cdp => Ok(AcquisitionSpec::LoopbackCdp {
            data_policy: build_data_policy(
                opts.data_mode,
                opts.user_data_dir,
                opts.allow_attach_running,
            )?,
            extra_args: opts.args,
            wait_ms: opts.wait_ms,
        }),
        RecipeRouteArg::GeckoBidi => Ok(AcquisitionSpec::GeckoBidi {
            data_policy: build_data_policy(
                opts.data_mode,
                opts.user_data_dir,
                opts.allow_attach_running,
            )?,
            extra_args: opts.args,
            wait_ms: opts.wait_ms,
        }),
        RecipeRouteArg::Webview2 => {
            if opts.user_data_dir.is_some() {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--user-data-dir is not used with --route webview2",
                ));
            }
            Ok(AcquisitionSpec::AttachWebview2 {
                wait_ms: opts.wait_ms,
            })
        }
        RecipeRouteArg::ElectronGadget | RecipeRouteArg::Webkit => {
            if opts.user_data_dir.is_some() {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "--user-data-dir is not used with Frida session routes",
                ));
            }
            let route_name = if matches!(opts.route, RecipeRouteArg::ElectronGadget) {
                "electron-gadget"
            } else {
                "webkit"
            };
            Ok(AcquisitionSpec::FridaSession {
                route: route_name.to_owned(),
                gadget: opts.gadget,
                launcher: opts.launcher.map(|l| launcher_to_str(l).to_owned()),
                extra_args: opts.args,
            })
        }
    }
}

pub(crate) fn run(action: RecipeCommand) -> Result<Value> {
    match action {
        RecipeCommand::Compile {
            app,
            route,
            data_mode,
            user_data_dir,
            allow_attach_running,
            gadget,
            launcher,
            wait_ms,
            args,
            output,
        } => {
            let acquire = build_acquisition_spec(CompileOptions {
                route,
                data_mode,
                user_data_dir,
                allow_attach_running,
                gadget,
                launcher,
                wait_ms,
                args,
            })?;
            let compiled = HostRecipe::compile(&app, acquire)?;
            compiled.save_atomic(&output)?;
            Ok(json!({
                "output": output,
                "recipe": compiled,
            }))
        }
        RecipeCommand::Verify {
            host,
            app,
            write_renewed,
        } => {
            let recipe = HostRecipe::load(&host)?;
            let report = recipe.verify(app.as_deref())?;
            let wrote_renewed = if write_renewed && let Some(ref updated) = report.updated_recipe {
                recipe.write_renewal(&host, updated)?;
                true
            } else {
                false
            };
            Ok(json!({
                "status": report.status,
                "scanned_full_host": report.scanned_full_host,
                "executable": report.executable,
                "exe_digest": report.exe_digest,
                "host_fingerprint": report.host_fingerprint,
                "wrote_renewed": wrote_renewed,
            }))
        }
        RecipeCommand::Run {
            host,
            bindings,
            app,
            skip_verify,
            write_renewed,
        } => {
            // Preflight host recipe, all payload bindings, and all local bundle manifests before launching any target.
            let host_recipe = HostRecipe::load(&host)?;
            let mut parsed_bindings = Vec::with_capacity(bindings.len());
            for path in &bindings {
                let binding = PayloadBinding::load(path)?;
                binding.preflight_bundle()?;
                parsed_bindings.push(binding);
            }
            for binding in parsed_bindings
                .iter()
                .take(parsed_bindings.len().saturating_sub(1))
            {
                if matches!(
                    binding.deliver,
                    DeliverySpec::Preload { duration_ms: 0, .. }
                ) {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        format!(
                            "PayloadBinding '{}' uses unbounded preload (duration_ms: 0) before subsequent bindings",
                            binding.binding_id
                        ),
                    ));
                }
            }

            let target_app = app.as_deref().unwrap_or(&host_recipe.app_path);
            let (executable, host_family, engine, fingerprint_json) = if skip_verify {
                let exe = resolve_fast_executable(target_app)?;
                (
                    exe,
                    host_recipe.host_fingerprint.host_family,
                    host_recipe.host_fingerprint.engine.clone(),
                    json!({ "status": "skipped", "scanned_full_host": false }),
                )
            } else {
                let report = host_recipe.verify(app.as_deref())?;
                let wrote_renewed =
                    if write_renewed && let Some(ref updated) = report.updated_recipe {
                        host_recipe.write_renewal(&host, updated)?;
                        true
                    } else {
                        false
                    };
                let fp_json = json!({
                    "status": report.status,
                    "scanned_full_host": report.scanned_full_host,
                    "exe_digest": report.exe_digest,
                    "wrote_renewed": wrote_renewed,
                });
                (
                    report.executable,
                    report.host_fingerprint.host_family,
                    report.host_fingerprint.engine,
                    fp_json,
                )
            };

            let (mut session, backend) = acquire_once(
                target_app,
                &executable,
                host_family,
                &engine,
                &host_recipe.acquire,
            )?;
            let binding_results = run_bindings(backend.as_ref(), &parsed_bindings)
                .map_err(|err| session.on_failure(err))?;

            Ok(json!({
                "fingerprint": fingerprint_json,
                "session": session.descriptor,
                "bindings": binding_results,
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_data_policy_rejects_user_data_dir_with_user_profile() {
        let err = build_data_policy(
            DataModeArg::UserProfile,
            Some(PathBuf::from("/tmp/prof")),
            true,
        )
        .unwrap_err();
        assert_eq!(err.kind, ErrorKind::InvalidInput);
        assert!(build_data_policy(DataModeArg::UserProfile, None, false).is_ok());
        assert!(
            build_data_policy(
                DataModeArg::IsolatedSandbox,
                Some(PathBuf::from("/tmp/prof")),
                true
            )
            .is_ok()
        );
    }

    #[test]
    fn build_acquisition_spec_rejects_user_data_dir_for_webview2_and_frida() {
        assert_eq!(
            build_acquisition_spec(CompileOptions {
                route: RecipeRouteArg::Webview2,
                data_mode: DataModeArg::IsolatedSandbox,
                user_data_dir: Some(PathBuf::from("/tmp/p")),
                allow_attach_running: true,
                gadget: None,
                launcher: None,
                wait_ms: 5000,
                args: vec![],
            })
            .unwrap_err()
            .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            build_acquisition_spec(CompileOptions {
                route: RecipeRouteArg::Webkit,
                data_mode: DataModeArg::IsolatedSandbox,
                user_data_dir: Some(PathBuf::from("/tmp/p")),
                allow_attach_running: true,
                gadget: None,
                launcher: Some(LauncherArg::LaunchServices),
                wait_ms: 5000,
                args: vec![],
            })
            .unwrap_err()
            .kind,
            ErrorKind::InvalidInput
        );
        assert!(parse_frida_route("unknown").is_err());
        assert!(parse_frida_route("electron-gadget").is_ok());
        assert!(parse_frida_route("webkit").is_ok());
    }
}
