use crate::{
    args::{LauncherArg, SessionRouteArg, WaitStageArg},
    commands::page::read_eval_source,
};
use injectra_core::{Error, ErrorKind, Result};
use injectra_frida::{
    LaunchSessionRequest, LauncherMode, RegisterSessionRequest, SessionRoute,
    WindowsV8AttachRequest, attach_windows_v8, ensure_windows_v8_supported, launch_session,
    register_session, verify_session,
};
use serde_json::{Value, json};
use std::path::PathBuf;

pub(crate) fn session_route(route: SessionRouteArg) -> Result<SessionRoute> {
    match route {
        SessionRouteArg::ElectronGadget => Ok(SessionRoute::ElectronGadget),
        SessionRouteArg::Webkit => Ok(SessionRoute::Webkit),
        SessionRouteArg::Cdp | SessionRouteArg::GeckoBidi => Err(Error::prepare(
            ErrorKind::InvalidInput,
            "CDP and gecko-bidi routes launch directly and have no Frida session descriptor",
        )),
    }
}

pub(crate) fn launcher_mode(mode: LauncherArg) -> LauncherMode {
    match mode {
        LauncherArg::Direct => LauncherMode::Direct,
        LauncherArg::LaunchServices => LauncherMode::LaunchServices,
    }
}

pub(crate) fn discover(app: Option<PathBuf>, pid: Option<u32>) -> Result<Value> {
    Ok(
        serde_json::to_value(injectra_hosts::discover_running(app.as_deref(), pid)?)
            .expect("discovery report serializes"),
    )
}

pub(crate) fn wait(
    app: Option<PathBuf>,
    pid: Option<u32>,
    stage: WaitStageArg,
    wait_ms: u64,
    poll_ms: u64,
) -> Result<Value> {
    let target_stage = match stage {
        WaitStageArg::WebReadyCdp => injectra_hosts::WaitStage::WebReadyCdp,
        WaitStageArg::WebReadyBidi => injectra_hosts::WaitStage::WebReadyBidi,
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

pub(crate) struct LaunchArgs {
    pub(crate) app: PathBuf,
    pub(crate) gadget: Option<PathBuf>,
    pub(crate) route: SessionRouteArg,
    pub(crate) launcher: LauncherArg,
    pub(crate) port: Option<u16>,
    pub(crate) user_data_dir: Option<PathBuf>,
    pub(crate) wait_ms: u64,
    pub(crate) output: Option<PathBuf>,
    pub(crate) args: Vec<String>,
}

pub(crate) fn launch(req: LaunchArgs) -> Result<Value> {
    if req.route == SessionRouteArg::Cdp || req.route == SessionRouteArg::GeckoBidi {
        injectra_hosts::launch_loopback_session(
            &req.app,
            if req.route == SessionRouteArg::Cdp {
                "cdp"
            } else {
                "gecko-bidi"
            },
            req.port,
            req.user_data_dir.as_deref(),
            &req.args,
            req.wait_ms,
        )
    } else {
        launch_session(&LaunchSessionRequest {
            app: req.app,
            gadget: req.gadget,
            arguments: req.args,
            route: session_route(req.route)?,
            launcher: launcher_mode(req.launcher),
            output: req.output,
        })
    }
}

pub(crate) fn register(state: PathBuf, output: PathBuf, route: SessionRouteArg) -> Result<Value> {
    register_session(&RegisterSessionRequest {
        state,
        output,
        route: session_route(route)?,
    })
}

pub(crate) fn verify(session: PathBuf, route: Option<SessionRouteArg>) -> Result<Value> {
    verify_session(&session, route.map(session_route).transpose()?)
}

pub(crate) struct AttachV8Args {
    pub(crate) app: Option<PathBuf>,
    pub(crate) pid: Option<u32>,
    pub(crate) exe: Option<PathBuf>,
    pub(crate) started: Option<u64>,
    pub(crate) module: Option<PathBuf>,
    pub(crate) bootstrap_output: Option<PathBuf>,
    pub(crate) source_file: Option<PathBuf>,
}

pub(crate) fn attach_v8(req: AttachV8Args) -> Result<Value> {
    ensure_windows_v8_supported()?;
    let resolved = injectra_hosts::resolve_windows_v8_target(
        req.app.as_deref(),
        req.pid,
        req.exe.as_deref(),
        req.module.as_deref(),
    )?;
    if let Some(out_dir) = req.bootstrap_output {
        let (artifact, bootstrap_path) = injectra_preparation::prepare_attached_bootstrap(
            &out_dir,
            &resolved.exe,
            resolved.pid,
        )?;
        let source = injectra_preparation::v8_bootstrap_source(&bootstrap_path);
        let dispatch = attach_windows_v8(&WindowsV8AttachRequest {
            pid: resolved.pid,
            exe: resolved.exe.clone(),
            started: req.started,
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
        let source = read_eval_source(None, req.source_file)?;
        attach_windows_v8(&WindowsV8AttachRequest {
            pid: resolved.pid,
            exe: resolved.exe,
            started: req.started,
            module: resolved.module,
            source,
        })
    }
}
