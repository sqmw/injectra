use super::HostFamily;
use crate::LaunchPlan;
use injectra_core::{Error, ErrorKind, Result};
use std::{collections::BTreeMap, path::PathBuf};

pub(crate) const JCEF_LAUNCH_UNSUPPORTED_MSG: &str = "JCEF host does not support Chromium CLI debugging flags (reason_code: jcef_jvm_debug_property); enable -Dide.browser.jcef.debug.port=<PORT> via JVM options or host registry, launch the host externally, and attach via CDP (or use a user-profile recipe with allow_attach_running=true)";

pub(crate) fn launch_plan_for_host(
    executable: PathBuf,
    host_family: HostFamily,
    engine: &str,
    is_jcef: bool,
    port: u16,
) -> Result<LaunchPlan> {
    if port == 0 {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "debugging port must be nonzero",
        ));
    }
    if is_jcef {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            JCEF_LAUNCH_UNSUPPORTED_MSG,
        ));
    }
    match host_family {
        HostFamily::Gecko => Ok(gecko_bidi_plan(executable, port)),
        HostFamily::QtWebEngine => Ok(qtwebengine_cdp_plan(executable, port)),
        HostFamily::SystemWebview => {
            if engine == "webview2" {
                Ok(webview2_cdp_plan(executable, port))
            } else {
                Err(Error::prepare(
                    ErrorKind::Unsupported,
                    format!(
                        "SystemWebview engine ({engine}) does not support a loopback CDP launch plan"
                    ),
                ))
            }
        }
        HostFamily::CustomChromium => Ok(custom_chromium_cdp_plan(executable, port)),
        HostFamily::Electron | HostFamily::Nwjs | HostFamily::Cef => {
            Ok(chromium_cdp_plan(executable, port))
        }
    }
}

pub(super) fn chromium_cdp_plan(executable: PathBuf, port: u16) -> LaunchPlan {
    LaunchPlan {
        executable,
        arguments: vec![
            format!("--remote-debugging-port={port}"),
            "--remote-debugging-address=127.0.0.1".into(),
        ],
        environment: BTreeMap::new(),
        note: "Plan only; does not launch, restart or modify the app. Verify loopback binding and target identity before injection.",
    }
}

pub(super) fn custom_chromium_cdp_plan(executable: PathBuf, port: u16) -> LaunchPlan {
    LaunchPlan {
        executable,
        arguments: vec![
            format!("--remote-debugging-port={port}"),
            "--remote-debugging-address=127.0.0.1".into(),
        ],
        environment: BTreeMap::new(),
        note: "Plan only; does not launch, restart or modify the app. Chromium 136+ browsers require a non-default --user-data-dir for --remote-debugging-port; verify loopback binding and target identity before injection.",
    }
}

pub(super) fn qtwebengine_cdp_plan(executable: PathBuf, port: u16) -> LaunchPlan {
    let mut environment = BTreeMap::new();
    environment.insert(
        "QTWEBENGINE_REMOTE_DEBUGGING".into(),
        format!("127.0.0.1:{port}"),
    );
    environment.insert(
        "QTWEBENGINE_CHROMIUM_FLAGS".into(),
        "--remote-allow-origins=*".into(),
    );
    LaunchPlan {
        executable,
        arguments: Vec::new(),
        environment,
        note: "Plan only; does not launch, restart or modify the app. QtWebEngine activates CDP via environment variables without Chromium CLI flags; verify loopback binding and target identity before injection.",
    }
}

pub(super) fn gecko_bidi_plan(executable: PathBuf, port: u16) -> LaunchPlan {
    let mut environment = BTreeMap::new();
    environment.insert("MOZ_REMOTE_ALLOW_SYSTEM_ACCESS".into(), "1".into());
    LaunchPlan {
        executable,
        arguments: vec![
            "-no-remote".into(),
            "-new-instance".into(),
            "--remote-debugging-port".into(),
            port.to_string(),
        ],
        environment,
        note: "Plan only; does not launch, restart or modify the app. Pair with an isolated -profile directory and --backend gecko-bidi.",
    }
}

pub(super) fn webview2_cdp_plan(executable: PathBuf, port: u16) -> LaunchPlan {
    let mut environment = BTreeMap::new();
    environment.insert(
        "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS".into(),
        format!("--remote-debugging-port={port} --remote-debugging-address=127.0.0.1"),
    );
    LaunchPlan {
        executable,
        arguments: Vec::new(),
        environment,
        note: "Plan only; does not launch, restart or modify the app. Verify loopback binding and target identity before injection.",
    }
}
