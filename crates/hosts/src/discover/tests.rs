#[cfg(target_os = "macos")]
use super::process::detect_macos_web_engine_loaded;
use super::{
    DiscoveredProcess, ProcessDiscoveryReport, WaitStage, discover_running,
    loopback::prepare_loopback_command,
    probe::{extract_cdp_port, is_bidi_endpoint_ready},
    process::{RawProcess, is_auxiliary_process},
    wait_for_host_stage,
};
use crate::{HostFamily, inspect::launch_plan_for_host};
use injectra_core::ErrorKind;
use std::{
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener},
    path::PathBuf,
    thread,
};

#[test]
fn extracts_cdp_port_and_classifies_auxiliary_processes() {
    assert_eq!(
        extract_cdp_port("\"App.exe\" --remote-debugging-port=9229 --foo"),
        Some(9229)
    );
    assert_eq!(
        extract_cdp_port("App --remote-debugging-port 9333"),
        Some(9333)
    );
    let dir = std::env::temp_dir().join("injectra-discover-active-port-test");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("DevToolsActivePort"),
        "9444\n/devtools/browser/1\n",
    )
    .unwrap();
    let cmd = format!("App --user-data-dir=\"{}\"", dir.display());
    assert_eq!(extract_cdp_port(&cmd), Some(9444));
    let _ = fs::remove_dir_all(&dir);

    let renderer = RawProcess {
        pid: 2,
        parent_pid: Some(1),
        executable: PathBuf::from("/Applications/Demo.app/Contents/MacOS/Demo"),
        command_line: "/Applications/Demo.app/Contents/MacOS/Demo --type=renderer".into(),
    };
    assert!(is_auxiliary_process(&renderer));

    let main_proc = RawProcess {
        pid: 1,
        parent_pid: Some(0),
        executable: PathBuf::from("/Applications/Demo.app/Contents/MacOS/Demo"),
        command_line: "/Applications/Demo.app/Contents/MacOS/Demo".into(),
    };
    assert!(!is_auxiliary_process(&main_proc));
}

#[test]
fn discover_running_requires_app_or_pid() {
    let err = discover_running(None, None).unwrap_err();
    assert_eq!(err.kind, ErrorKind::InvalidInput);
    let wait_err = wait_for_host_stage(None, None, WaitStage::WebReadyCdp, 100, 50).unwrap_err();
    assert_eq!(
        (wait_err.kind, wait_err.certainty),
        (
            ErrorKind::InvalidInput,
            injectra_core::Certainty::NotExecuted
        )
    );
    assert!(WaitStage::WebEngineLoaded.satisfied_by("web_ready_cdp"));
    assert!(WaitStage::WebEngineLoaded.satisfied_by("web_ready_bidi"));
    assert!(WaitStage::WebEngineLoaded.satisfied_by("web_engine_loaded"));
    assert!(!WaitStage::WebReadyCdp.satisfied_by("web_engine_loaded"));
    assert!(!WaitStage::WebReadyCdp.satisfied_by("web_ready_bidi"));
    assert_eq!(WaitStage::WebReadyBidi.as_str(), "web_ready_bidi");
    assert!(WaitStage::WebReadyBidi.satisfied_by("web_ready_bidi"));
    assert!(!WaitStage::WebReadyBidi.satisfied_by("web_ready_cdp"));
    assert!(!WaitStage::WebReadyBidi.satisfied_by("web_engine_loaded"));
    let bidi_err = wait_for_host_stage(None, None, WaitStage::WebReadyBidi, 100, 50).unwrap_err();
    assert_eq!(
        (bidi_err.kind, bidi_err.certainty),
        (
            ErrorKind::InvalidInput,
            injectra_core::Certainty::NotExecuted
        )
    );
    let exited_err =
        wait_for_host_stage(None, Some(u32::MAX), WaitStage::WebReadyBidi, 100, 50).unwrap_err();
    assert_eq!(exited_err.kind, ErrorKind::TargetNotFound);
    let exited_msg = exited_err.to_string();
    assert!(exited_msg.contains("web_ready_bidi"), "{exited_msg}");
    assert!(exited_msg.contains("transitions:"), "{exited_msg}");

    let sample_proc = DiscoveredProcess {
        pid: 42,
        parent_pid: None,
        executable: PathBuf::from("/Applications/Firefox.app/Contents/MacOS/firefox"),
        role: "main",
        remote_debugging_port: Some(9222),
        cdp_ready: false,
        bidi_ready: true,
        v8_modules: Vec::new(),
        web_engine_loaded: true,
    };
    let dual_report = ProcessDiscoveryReport {
        target_path: None,
        host_family: None,
        engine: Some("gecko"),
        host_stage: "web_ready_cdp",
        active_cdp_ports: vec![9222],
        active_bidi_ports: vec![9223],
        main_candidates: vec![sample_proc],
        auxiliary_count: 0,
        disk_v8_modules: Vec::new(),
        recommended_routes: Vec::new(),
    };
    assert_eq!(
        WaitStage::WebReadyBidi.satisfied_by_report(&dual_report),
        Some("web_ready_bidi")
    );
    assert_eq!(
        WaitStage::WebReadyCdp.satisfied_by_report(&dual_report),
        Some("web_ready_cdp")
    );
    let empty_report = ProcessDiscoveryReport {
        main_candidates: Vec::new(),
        host_stage: "not_running",
        ..dual_report
    };
    assert_eq!(
        WaitStage::WebReadyBidi.satisfied_by_report(&empty_report),
        None
    );
}

#[test]
fn probes_webdriver_bidi_status_endpoint_over_loopback() {
    // 1. Firefox Remote Agent WebSocket BiDi handshake at /session (101 Switching Protocols)
    let ws_listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let ws_port = ws_listener.local_addr().unwrap().port();
    let ws_handle = thread::spawn(move || {
        if let Ok((mut stream, _)) = ws_listener.accept() {
            let mut req = [0u8; 512];
            let n = stream.read(&mut req).unwrap_or(0);
            let req_text = String::from_utf8_lossy(&req[..n]);
            assert!(
                req_text.starts_with("GET /session HTTP/1.1\r\n"),
                "{req_text}"
            );
            let expected_host = format!("Host: 127.0.0.1:{ws_port}\r\n");
            assert!(
                req_text.contains(&expected_host),
                "missing host: {req_text}"
            );
            let resp = "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n\r\n";
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    assert!(is_bidi_endpoint_ready(ws_port));
    let _ = ws_handle.join();

    // 2. Fallback HTTP /status WebDriver endpoint (split TCP writes)
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = thread::spawn(move || {
        for _ in 0..2 {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut req = [0u8; 512];
                let n = stream.read(&mut req).unwrap_or(0);
                let req_text = String::from_utf8_lossy(&req[..n]);
                let expected_host = format!("Host: 127.0.0.1:{port}\r\n");
                assert!(
                    req_text.contains(&expected_host),
                    "missing host: {req_text}"
                );
                if req_text.starts_with("GET /session ") {
                    let _ =
                        stream.write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n");
                } else {
                    let body = r#"{"value":{"ready":true,"message":""}}"#;
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(header.as_bytes());
                    let _ = stream.flush();
                    thread::sleep(std::time::Duration::from_millis(10));
                    let _ = stream.write_all(body.as_bytes());
                }
            }
        }
    });
    assert!(is_bidi_endpoint_ready(port));
    let _ = handle.join();
}

#[test]
fn prepare_loopback_command_respects_user_profile_vs_isolated_sandbox() {
    let empty_env = std::collections::BTreeMap::new();
    let exe = PathBuf::from("/tmp/fake-app/App");
    let cdp_plan =
        launch_plan_for_host(exe.clone(), HostFamily::Electron, "chromium", false, 9222).unwrap();
    let (_cmd_user, args_user) = prepare_loopback_command(
        &cdp_plan,
        HostFamily::Electron,
        "chromium",
        "cdp",
        None,
        &[],
        &empty_env,
    );
    assert!(!args_user.iter().any(|a| a.starts_with("--user-data-dir=")));

    let sandbox_dir = PathBuf::from("/tmp/isolated-prof");
    let (_cmd_iso, args_iso) = prepare_loopback_command(
        &cdp_plan,
        HostFamily::Electron,
        "chromium",
        "cdp",
        Some(&sandbox_dir),
        &[],
        &empty_env,
    );
    assert!(
        args_iso
            .iter()
            .any(|a| a == &format!("--user-data-dir={}", sandbox_dir.display()))
    );

    // QtWebEngine never appends --user-data-dir on argv, activates CDP via env, and isolates via sandbox env.
    let qt_plan = launch_plan_for_host(
        exe.clone(),
        HostFamily::QtWebEngine,
        "chromium",
        false,
        9225,
    )
    .unwrap();
    let (cmd_qt, args_qt) = prepare_loopback_command(
        &qt_plan,
        HostFamily::QtWebEngine,
        "chromium",
        "cdp",
        Some(&sandbox_dir),
        &[],
        &empty_env,
    );
    assert!(args_qt.is_empty());
    assert!(cmd_qt.get_envs().any(|(k, v)| {
        k == "QTWEBENGINE_REMOTE_DEBUGGING" && v == Some(std::ffi::OsStr::new("127.0.0.1:9225"))
    }));
    #[cfg(target_os = "macos")]
    {
        assert!(
            cmd_qt
                .get_envs()
                .any(|(k, v)| { k == "HOME" && v == Some(sandbox_dir.as_os_str()) })
        );
        assert!(
            cmd_qt
                .get_envs()
                .any(|(k, v)| { k == "CFFIXED_USER_HOME" && v == Some(sandbox_dir.as_os_str()) })
        );
        assert!(cmd_qt.get_envs().any(|(k, v)| {
            k == "XDG_CONFIG_HOME" && v == Some(sandbox_dir.join(".config").as_os_str())
        }));
    }
    #[cfg(target_os = "windows")]
    {
        assert!(
            cmd_qt
                .get_envs()
                .any(|(k, v)| { k == "USERPROFILE" && v == Some(sandbox_dir.as_os_str()) })
        );
        assert!(cmd_qt.get_envs().any(|(k, v)| {
            k == "APPDATA" && v == Some(sandbox_dir.join("AppData").join("Roaming").as_os_str())
        }));
    }

    // UserProfile (None) must not inject sandbox HOME/USERPROFILE overrides; extra_env overrides sandbox defaults.
    let (cmd_qt_user, _) = prepare_loopback_command(
        &qt_plan,
        HostFamily::QtWebEngine,
        "chromium",
        "cdp",
        None,
        &[],
        &empty_env,
    );
    assert!(
        !cmd_qt_user
            .get_envs()
            .any(|(k, _)| k == "HOME" || k == "USERPROFILE")
    );
    let mut custom_env = std::collections::BTreeMap::new();
    #[cfg(unix)]
    custom_env.insert("HOME".into(), "/tmp/custom-qt-home".into());
    #[cfg(windows)]
    custom_env.insert("USERPROFILE".into(), r"C:\custom-qt-home".into());
    let (cmd_qt_override, _) = prepare_loopback_command(
        &qt_plan,
        HostFamily::QtWebEngine,
        "chromium",
        "cdp",
        Some(&sandbox_dir),
        &[],
        &custom_env,
    );
    #[cfg(unix)]
    assert!(
        cmd_qt_override.get_envs().any(|(k, v)| {
            k == "HOME" && v == Some(std::ffi::OsStr::new("/tmp/custom-qt-home"))
        })
    );
    #[cfg(windows)]
    assert!(cmd_qt_override.get_envs().any(|(k, v)| {
        k == "USERPROFILE" && v == Some(std::ffi::OsStr::new(r"C:\custom-qt-home"))
    }));

    let gecko_plan =
        launch_plan_for_host(exe.clone(), HostFamily::Gecko, "gecko", false, 9333).unwrap();
    let (_cmd_gu, args_gu) = prepare_loopback_command(
        &gecko_plan,
        HostFamily::Gecko,
        "gecko",
        "gecko-bidi",
        None,
        &[],
        &empty_env,
    );
    assert!(!args_gu.iter().any(|a| a == "-profile"));
    let (_cmd_gi, args_gi) = prepare_loopback_command(
        &gecko_plan,
        HostFamily::Gecko,
        "gecko",
        "gecko-bidi",
        Some(&sandbox_dir),
        &[],
        &empty_env,
    );
    assert_eq!(&args_gi[0], "-profile");

    let wv2_plan = launch_plan_for_host(
        exe.clone(),
        HostFamily::SystemWebview,
        "webview2",
        false,
        9444,
    )
    .unwrap();
    let (cmd_wv2_user, args_wv2_user) = prepare_loopback_command(
        &wv2_plan,
        HostFamily::SystemWebview,
        "webview2",
        "cdp",
        None,
        &[],
        &empty_env,
    );
    assert!(args_wv2_user.is_empty());
    assert!(
        !cmd_wv2_user
            .get_envs()
            .any(|(k, _)| k == "WEBVIEW2_USER_DATA_FOLDER")
    );
    let custom_env = std::collections::BTreeMap::from([("INJECTRA_EXTRA".into(), "1".into())]);
    let (cmd_wv2_iso, _args_wv2_iso) = prepare_loopback_command(
        &wv2_plan,
        HostFamily::SystemWebview,
        "webview2",
        "cdp",
        Some(&sandbox_dir),
        &[],
        &custom_env,
    );
    assert!(
        cmd_wv2_iso.get_envs().any(|(k, v)| {
            k == "WEBVIEW2_USER_DATA_FOLDER" && v == Some(sandbox_dir.as_os_str())
        })
    );
    assert!(
        cmd_wv2_iso
            .get_envs()
            .any(|(k, v)| k == "INJECTRA_EXTRA" && v == Some(std::ffi::OsStr::new("1")))
    );

    // Regular CEF keeps Chromium CDP launch plan; JCEF fails closed with Unsupported.
    let cef_plan =
        launch_plan_for_host(exe.clone(), HostFamily::Cef, "chromium", false, 9226).unwrap();
    assert!(
        cef_plan
            .arguments
            .iter()
            .any(|a| a == "--remote-debugging-port=9226")
    );
    let jcef_err = launch_plan_for_host(exe, HostFamily::Cef, "chromium", true, 9226).unwrap_err();
    assert_eq!(jcef_err.kind, injectra_core::ErrorKind::Unsupported);
    assert!(jcef_err.to_string().contains("jcef_jvm_debug_property"));
}

#[test]
fn jcef_session_launch_and_cold_acquire_fail_closed_without_creating_sandbox_dir() {
    use crate::{
        acquire::DataDirPolicy,
        discover::{LoopbackAcquireRequest, acquire_managed_loopback, launch_loopback_session},
    };
    use std::time::{SystemTime, UNIX_EPOCH};

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("injectra-jcef-guard-{nonce}"));
    let bin_dir = root.join("bin");
    let jbr_bin = root.join("jbr/bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    std::fs::create_dir_all(&jbr_bin).unwrap();
    let launcher = bin_dir.join("idea64.exe");
    std::fs::write(&launcher, b"MZ-idea").unwrap();
    std::fs::write(jbr_bin.join("jcef.dll"), b"MZ-jcef").unwrap();
    std::fs::write(jbr_bin.join("libcef.dll"), b"MZ-cef").unwrap();

    let sandbox_dir = root.join("should-never-exist");
    let err = launch_loopback_session(&launcher, "cdp", Some(9558), Some(&sandbox_dir), &[], 1000)
        .unwrap_err();
    assert_eq!(err.kind, injectra_core::ErrorKind::Unsupported);
    assert_eq!(err.certainty, injectra_core::Certainty::NotExecuted);
    assert!(
        !sandbox_dir.exists(),
        "launch_loopback_session must not create sandbox dir for rejected JCEF"
    );

    let empty_env = std::collections::BTreeMap::new();
    for policy in [
        DataDirPolicy::IsolatedSandbox {
            dir: Some(sandbox_dir.clone()),
        },
        DataDirPolicy::UserProfile {
            allow_attach_running: false,
        },
        DataDirPolicy::UserProfile {
            allow_attach_running: true,
        },
    ] {
        let req = LoopbackAcquireRequest {
            app: &launcher,
            executable: &launcher,
            host_family: HostFamily::Cef,
            engine: "chromium",
            route: "cdp",
            requested_port: Some(9559),
            data_policy: &policy,
            extra_args: &[],
            extra_env: &empty_env,
            wait_ms: 1000,
        };
        let acq_err = match acquire_managed_loopback(&req) {
            Ok(_) => panic!("expected JCEF acquire_managed_loopback to fail closed"),
            Err(err) => err,
        };
        assert_eq!(acq_err.kind, injectra_core::ErrorKind::Unsupported);
        assert_eq!(acq_err.certainty, injectra_core::Certainty::NotExecuted);
        assert!(
            !sandbox_dir.exists(),
            "acquire_managed_loopback must not create sandbox dir for rejected JCEF"
        );
    }

    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(target_os = "macos")]
#[test]
fn macos_web_engine_detection_ignores_generic_system_frameworks() {
    let system_only = vec![
        PathBuf::from("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation"),
        PathBuf::from("/System/Library/Frameworks/AppKit.framework/Versions/C/AppKit"),
    ];
    assert!(!detect_macos_web_engine_loaded(&system_only));

    let with_qt = vec![
        PathBuf::from("/System/Library/Frameworks/AppKit.framework/Versions/C/AppKit"),
        PathBuf::from(
            "/Applications/Demo.app/Contents/Frameworks/QtWebEngineCore.framework/QtWebEngineCore",
        ),
    ];
    assert!(detect_macos_web_engine_loaded(&with_qt));

    let with_jcef = vec![PathBuf::from(
        "/Applications/IDE.app/Contents/jbr/Contents/Home/lib/libjcef.dylib",
    )];
    assert!(detect_macos_web_engine_loaded(&with_jcef));
}
