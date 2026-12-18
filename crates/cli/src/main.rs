mod args;
mod backend;
mod dev;
mod recipe;
use args::{Args, Command, LauncherArg, SessionCommand, SessionRouteArg, WaitStageArg};
use clap::Parser;
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_frida::{
    LaunchSessionRequest, LauncherMode, RegisterSessionRequest, SessionRoute,
    WindowsV8AttachRequest, attach_windows_v8, ensure_windows_v8_supported, launch_session,
    register_session, verify_session,
};
use serde_json::{Value, json};
use std::{
    ffi::OsStr,
    fs,
    io::Read,
    path::PathBuf,
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

const EVAL_LIMIT: u64 = 1024 * 1024;

fn read_eval_source(expression: Option<String>, file: Option<PathBuf>) -> Result<String> {
    if let Some(expr) = expression {
        return Ok(expr);
    }
    let path = file.ok_or("either --expression or --file is required")?;
    let mut text = String::new();
    fs::File::open(path)?
        .take(EVAL_LIMIT + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > EVAL_LIMIT {
        return Err("evaluation file exceeds 1 MiB".into());
    }
    Ok(text)
}

fn has_machine_flag<I, T>(args: I) -> bool
where
    I: IntoIterator<Item = T>,
    T: AsRef<OsStr>,
{
    args.into_iter()
        .skip(1)
        .take_while(|arg| arg.as_ref() != "--")
        .any(|arg| arg.as_ref() == "--machine")
}

fn machine_exit_code(certainty: Certainty) -> ExitCode {
    match certainty {
        Certainty::NotExecuted => ExitCode::from(3),
        Certainty::Executed => ExitCode::from(4),
        Certainty::Unknown => ExitCode::from(5),
    }
}

fn machine_error_envelope(
    kind: ErrorKind,
    phase: Phase,
    certainty: Certainty,
    message: &str,
    causes: Vec<String>,
) -> Value {
    json!({
        "ok": false,
        "error": {
            "kind": kind.as_str(),
            "phase": phase.as_str(),
            "certainty": certainty.as_str(),
            "message": message,
            "causes": causes,
        }
    })
}

fn machine_ok_envelope(data: Value) -> Value {
    json!({ "ok": true, "data": data })
}

fn format_machine_error(error: &Error) -> Value {
    machine_error_envelope(
        error.kind,
        error.phase,
        error.certainty,
        &error.to_string(),
        error.causes(),
    )
}

fn session_route(route: SessionRouteArg) -> Result<SessionRoute> {
    match route {
        SessionRouteArg::ElectronGadget => Ok(SessionRoute::ElectronGadget),
        SessionRouteArg::Webkit => Ok(SessionRoute::Webkit),
        SessionRouteArg::Cdp | SessionRouteArg::GeckoBidi => Err(Error::prepare(
            ErrorKind::InvalidInput,
            "CDP and gecko-bidi routes launch directly and have no Frida session descriptor",
        )),
    }
}

fn launcher_mode(mode: LauncherArg) -> LauncherMode {
    match mode {
        LauncherArg::Direct => LauncherMode::Direct,
        LauncherArg::LaunchServices => LauncherMode::LaunchServices,
    }
}

fn run(args: Args) -> Result<Value> {
    match args.command {
        Command::Prepare {
            app,
            output,
            data_mode,
        } => {
            let data_mode = if data_mode == "shared" {
                injectra_preparation::DataMode::Shared
            } else {
                injectra_preparation::DataMode::Isolated
            };
            Ok(serde_json::to_value(injectra_preparation::prepare(
                &injectra_preparation::PrepareRequest {
                    source_app: app,
                    output_root: output,
                    data_mode,
                },
            )?)
            .expect("artifact serializes"))
        }
        Command::Dev {
            artifact,
            bundle,
            target,
            acknowledge_unknown,
        } => dev::run(
            &artifact,
            &bundle,
            target.as_deref(),
            acknowledge_unknown.as_deref(),
        ),
        Command::Targets {
            endpoint,
            include_frames,
            wait_ms,
            url_glob,
            title_contains,
            title_glob,
        } => {
            let backend = backend::create(endpoint)?;
            let targets = if url_glob.is_some() || title_contains.is_some() || title_glob.is_some()
            {
                let selector = injectra_web::TargetSelector {
                    url_glob,
                    title_contains,
                    title_glob,
                    context: if include_frames {
                        injectra_web::ContextFilter::Any
                    } else {
                        injectra_web::ContextFilter::MainFrame
                    },
                    cardinality: injectra_web::MatchCardinality::AllMatching,
                    ..Default::default()
                };
                injectra_application::select_targets_wait(
                    backend.as_ref(),
                    &selector,
                    wait_ms,
                    200,
                )?
            } else {
                injectra_application::targets_wait(backend.as_ref(), include_frames, wait_ms, 200)?
            };
            if include_frames {
                Ok(Value::Array(
                    targets
                        .into_iter()
                        .map(|t| {
                            json!({
                                "id": t.reference.key(),
                                "title": t.title,
                                "url": t.url,
                                "context": t.context,
                            })
                        })
                        .collect(),
                ))
            } else {
                // Preserve the v0.1 CLI wire format, without serializing internal identity.
                Ok(Value::Array(
                    targets
                        .into_iter()
                        .map(|t| json!({"id":t.reference.key(),"title":t.title,"url":t.url}))
                        .collect(),
                ))
            }
        }
        Command::Preload {
            endpoint,
            target,
            bundle,
            skip_initial_apply,
            remove_on_exit,
            duration_ms,
            ready_file,
        } => {
            let backend = backend::create(endpoint)?;
            let stop = Arc::new(AtomicBool::new(false));
            let signal = stop.clone();
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            rt.spawn(async move {
                let _ = tokio::signal::ctrl_c().await;
                signal.store(true, Ordering::Relaxed);
            });
            let _guard = rt.enter();
            let result = injectra_application::preload_watch(
                backend.as_ref(),
                &TargetRef::new(backend.id(), target),
                &bundle,
                &injectra_application::PreloadOptions {
                    apply_now: !skip_initial_apply,
                    remove_on_exit,
                    duration_ms,
                    ready_file,
                },
                &stop,
            );
            rt.shutdown_timeout(std::time::Duration::from_millis(100));
            result
        }
        Command::Apply {
            endpoint,
            target,
            bundle,
        } => {
            let backend = backend::create(endpoint)?;
            injectra_application::apply(
                backend.as_ref(),
                &TargetRef::new(backend.id(), target),
                &bundle,
            )
        }
        Command::Remove {
            endpoint,
            target,
            id,
        } => {
            let backend = backend::create(endpoint)?;
            injectra_application::remove(
                backend.as_ref(),
                &TargetRef::new(backend.id(), target),
                &id,
            )
        }
        Command::List { endpoint, target } => {
            let backend = backend::create(endpoint)?;
            injectra_application::list(backend.as_ref(), &TargetRef::new(backend.id(), target))
        }
        Command::Eval {
            endpoint,
            target,
            expression,
            file,
        } => {
            let source = read_eval_source(expression, file)?;
            let backend = backend::create(endpoint)?;
            injectra_application::eval(
                backend.as_ref(),
                &TargetRef::new(backend.id(), target),
                &source,
            )
        }
        Command::InspectApp { app, port } => Ok(serde_json::to_value(injectra_hosts::inspect_app(
            &app, port,
        )?)
        .expect("inspection report serializes")),
        Command::LaunchPlan { app, port } => Ok(serde_json::to_value(injectra_hosts::launch_plan(
            &app, port,
        )?)
        .expect("launch plan serializes")),
        Command::Session { action } => match action {
            SessionCommand::Discover { app, pid } => Ok(serde_json::to_value(
                injectra_hosts::discover_running(app.as_deref(), pid)?,
            )
            .expect("discovery report serializes")),
            SessionCommand::Wait {
                app,
                pid,
                stage,
                wait_ms,
                poll_ms,
            } => {
                let target_stage = match stage {
                    WaitStageArg::WebReadyCdp => injectra_hosts::WaitStage::WebReadyCdp,
                    WaitStageArg::WebEngineLoaded => injectra_hosts::WaitStage::WebEngineLoaded,
                };
                Ok(serde_json::to_value(injectra_hosts::wait_for_host_stage(
                    app.as_deref(),
                    pid,
                    target_stage,
                    wait_ms,
                    poll_ms,
                )?)
                .expect("wait report serializes"))
            }
            SessionCommand::Launch {
                app,
                gadget,
                route,
                launcher,
                port,
                user_data_dir,
                wait_ms,
                output,
                args,
            } => {
                if route == SessionRouteArg::Cdp || route == SessionRouteArg::GeckoBidi {
                    injectra_hosts::launch_loopback_session(
                        &app,
                        if route == SessionRouteArg::Cdp {
                            "cdp"
                        } else {
                            "gecko-bidi"
                        },
                        port,
                        user_data_dir.as_deref(),
                        &args,
                        wait_ms,
                    )
                } else {
                    launch_session(&LaunchSessionRequest {
                        app,
                        gadget,
                        arguments: args,
                        route: session_route(route)?,
                        launcher: launcher_mode(launcher),
                        output,
                    })
                }
            }
            SessionCommand::Register {
                state,
                output,
                route,
            } => register_session(&RegisterSessionRequest {
                state,
                output,
                route: session_route(route)?,
            }),
            SessionCommand::Verify { session, route } => {
                verify_session(&session, route.map(session_route).transpose()?)
            }
            SessionCommand::AttachV8 {
                app,
                pid,
                exe,
                started,
                module,
                bootstrap_output,
                source_file,
            } => {
                ensure_windows_v8_supported()?;
                let resolved = injectra_hosts::resolve_windows_v8_target(
                    app.as_deref(),
                    pid,
                    exe.as_deref(),
                    module.as_deref(),
                )?;
                if let Some(out_dir) = bootstrap_output {
                    let (artifact, bootstrap_path) =
                        injectra_preparation::prepare_attached_bootstrap(
                            &out_dir,
                            &resolved.exe,
                            resolved.pid,
                        )?;
                    let escaped = serde_json::to_string(&bootstrap_path.to_string_lossy())
                        .expect("path serializes");
                    let source = format!(
                        "(function(){{const r=(process.mainModule&&process.mainModule.require)||globalThis.require;if(typeof r!=='function')throw new Error('Node require unavailable in target isolate');return r({escaped});}})()"
                    );
                    let dispatch = attach_windows_v8(&WindowsV8AttachRequest {
                        pid: resolved.pid,
                        exe: resolved.exe.clone(),
                        started,
                        module: resolved.module.clone(),
                        source,
                    })?;
                    Ok(json!({
                        "artifact_file": artifact.artifact_file,
                        "controller_origin": artifact.controller_origin,
                        "pid": resolved.pid,
                        "exe": resolved.exe,
                        "module": resolved.module,
                        "entry_strategy": artifact.entry_strategy,
                        "dispatch": dispatch,
                    }))
                } else {
                    let source = read_eval_source(None, source_file)?;
                    attach_windows_v8(&WindowsV8AttachRequest {
                        pid: resolved.pid,
                        exe: resolved.exe,
                        started,
                        module: resolved.module,
                        source,
                    })
                }
            }
        },
        Command::Recipe { action } => recipe::run(action),
    }
}

fn print_single_line(value: &Value) {
    println!(
        "{}",
        serde_json::to_string(value).expect("JSON value serializes")
    );
}

fn main() -> ExitCode {
    let machine = has_machine_flag(std::env::args_os());
    let args = match Args::try_parse() {
        Ok(args) => args,
        Err(clap_err) => {
            if !clap_err.use_stderr() {
                let _ = clap_err.print();
                return ExitCode::SUCCESS;
            }
            if machine {
                let envelope = machine_error_envelope(
                    ErrorKind::InvalidInput,
                    Phase::Prepare,
                    Certainty::NotExecuted,
                    clap_err.to_string().trim_end(),
                    Vec::new(),
                );
                print_single_line(&envelope);
            } else {
                let _ = clap_err.print();
            }
            return ExitCode::from(2);
        }
    };
    let use_machine = args.machine;
    match run(args) {
        Ok(value) => {
            if use_machine {
                print_single_line(&machine_ok_envelope(value));
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&value).expect("JSON value serializes")
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            if use_machine {
                print_single_line(&format_machine_error(&error));
                machine_exit_code(error.certainty)
            } else {
                eprintln!("injectra: {error}");
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_machine_flag_ignores_binary_name_and_double_dash_tail() {
        assert!(has_machine_flag(["injectra", "--machine", "targets"]));
        assert!(has_machine_flag(["injectra", "targets", "--machine"]));
        assert!(!has_machine_flag(["--machine", "targets"]));
        assert!(!has_machine_flag(["injectra", "eval", "--", "--machine"]));
    }

    #[test]
    fn machine_exit_codes_and_envelopes_preserve_certainty_and_causes() {
        assert_eq!(machine_exit_code(Certainty::NotExecuted), ExitCode::from(3));
        assert_eq!(machine_exit_code(Certainty::Executed), ExitCode::from(4));
        assert_eq!(machine_exit_code(Certainty::Unknown), ExitCode::from(5));

        let ok = machine_ok_envelope(json!({"bundles": []}));
        assert_eq!(ok["ok"], json!(true));
        assert_eq!(ok["data"], json!({"bundles": []}));

        let err = Error::new(
            ErrorKind::Timeout,
            Phase::Execute,
            Certainty::Unknown,
            "timed out waiting for reply",
        )
        .caused_by(std::io::Error::other("read timed out"));
        let envelope = format_machine_error(&err);
        assert_eq!(envelope["ok"], json!(false));
        assert_eq!(envelope["error"]["kind"], json!("Timeout"));
        assert_eq!(envelope["error"]["phase"], json!("Execute"));
        assert_eq!(envelope["error"]["certainty"], json!("Unknown"));
        assert_eq!(
            envelope["error"]["message"],
            json!("timed out waiting for reply")
        );
        assert_eq!(envelope["error"]["causes"], json!(["read timed out"]));
    }

    #[test]
    fn read_eval_source_rejects_oversized_files() {
        let dir = std::env::temp_dir().join(format!("injectra-eval-test-{}", uuid_suffix()));
        fs::create_dir_all(&dir).unwrap();
        let ok_file = dir.join("ok.js");
        fs::write(&ok_file, "document.title").unwrap();
        assert_eq!(
            read_eval_source(None, Some(ok_file)).unwrap(),
            "document.title"
        );

        let big_file = dir.join("big.js");
        fs::write(&big_file, vec![b'a'; (EVAL_LIMIT as usize) + 1]).unwrap();
        assert!(read_eval_source(None, Some(big_file)).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    fn uuid_suffix() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    }
}
