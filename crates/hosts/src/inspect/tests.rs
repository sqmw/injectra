use super::{
    HostFamily, InspectionReport,
    binary_scan::{CHROMIUM_PORT_FILE_MARKER_UTF16, WEBVIEW2_STATIC_MARKER_UTF16},
    detectors::HostDetectorRegistry,
    evidence::HostEvidence,
    inspect_app,
};
use injectra_core::{ErrorKind, Result};
use injectra_platform_macos::{ApplicationInfo, CodeSignSummary, FrameworkInfo};
use std::{fs, path::PathBuf};

fn classify_macos_bundle(
    info: &ApplicationInfo,
    port: Option<u16>,
    has_handle_scope: Option<bool>,
    has_electron_fuse: Option<bool>,
    custom_chromium_component: Option<String>,
) -> Result<InspectionReport> {
    let mut evidence = HostEvidence::from_macos_with_overrides(
        info,
        has_handle_scope,
        has_electron_fuse,
        custom_chromium_component,
    );
    HostDetectorRegistry::for_evidence(&evidence).detect(&mut evidence, port)
}

fn mac_app(
    frameworks: Vec<FrameworkInfo>,
    linked_libraries: Vec<&str>,
    codesign: CodeSignSummary,
    resources_dir: PathBuf,
) -> ApplicationInfo {
    ApplicationInfo {
        bundle_path: PathBuf::from("/tmp/Test.app"),
        executable: PathBuf::from("/tmp/Test.app/Contents/MacOS/Test"),
        framework_details: frameworks,
        resources_dir,
        linked_libraries: linked_libraries.into_iter().map(str::to_owned).collect(),
        codesign,
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("injectra-inspect-test-{label}-{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn classifies_electron_36_vs_45_and_renamed_framework() {
    let dir = temp_dir("electron");
    let app_dir = dir.join("app");
    fs::create_dir_all(&app_dir).unwrap();
    fs::write(
        app_dir.join("package.json"),
        br#"{"name":"t","main":"main.js"}"#,
    )
    .unwrap();
    fs::write(app_dir.join("main.js"), b"console.log('ok');").unwrap();

    let info = mac_app(
        vec![FrameworkInfo {
            dir_name: "RenamedHost.framework".into(),
            bundle_id: Some("com.github.Electron.framework".into()),
            version: Some("36.4.0".into()),
            executable: None,
        }],
        vec![],
        CodeSignSummary::default(),
        dir.clone(),
    );
    let e36 = classify_macos_bundle(&info, Some(9222), Some(true), Some(true), None).unwrap();
    assert_eq!(e36.host_family, HostFamily::Electron);
    assert!(
        e36.routes
            .iter()
            .find(|r| r.route == "electron-gadget")
            .unwrap()
            .supported
    );
    assert_eq!(
        e36.launch_plan.as_ref().unwrap().arguments,
        [
            "--remote-debugging-port=9222",
            "--remote-debugging-address=127.0.0.1"
        ]
    );

    let e45 = classify_macos_bundle(&info, Some(9222), Some(false), Some(true), None).unwrap();
    let gadget = e45
        .routes
        .iter()
        .find(|r| r.route == "electron-gadget")
        .unwrap();
    assert!(!gadget.supported);
    assert!(gadget.blockers.iter().any(|b| b.contains("HandleScope")));
    assert!(
        gadget
            .reason_codes
            .contains(&"missing_v8_handlescope_export")
    );
    assert!(gadget.suggested_routes.contains(&"cdp"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn classifies_cef_nwjs_wkwebview_and_rejects_native_only() {
    let empty = temp_dir("empty");
    let cef = mac_app(
        vec![FrameworkInfo {
            dir_name: "Chromium Embedded Framework.framework".into(),
            bundle_id: Some("org.cef.framework".into()),
            version: Some("156.0.26".into()),
            executable: None,
        }],
        vec![],
        CodeSignSummary::default(),
        empty.clone(),
    );
    let cef_report = classify_macos_bundle(&cef, Some(9222), None, None, None).unwrap();
    assert_eq!(cef_report.host_family, HostFamily::Cef);
    assert!(cef_report.launch_plan.is_some());

    let nwjs = mac_app(
        vec![FrameworkInfo {
            dir_name: "nwjs Framework.framework".into(),
            bundle_id: Some("io.nwjs.nwjs.framework".into()),
            version: None,
            executable: None,
        }],
        vec![],
        CodeSignSummary::default(),
        empty.clone(),
    );
    assert_eq!(
        classify_macos_bundle(&nwjs, None, None, None, None)
            .unwrap()
            .host_family,
        HostFamily::Nwjs
    );

    let custom = mac_app(vec![], vec![], CodeSignSummary::default(), empty.clone());
    let custom_report = classify_macos_bundle(
        &custom,
        Some(9222),
        None,
        None,
        Some("Custom Engine.framework".into()),
    )
    .unwrap();
    assert_eq!(custom_report.host_family, HostFamily::CustomChromium);
    assert_eq!(custom_report.engine, "chromium");
    assert!(custom_report.launch_plan.is_some());

    let gecko = mac_app(
        vec![],
        vec!["/Applications/Firefox.app/Contents/MacOS/XUL"],
        CodeSignSummary::default(),
        empty.clone(),
    );
    let gecko_report = classify_macos_bundle(&gecko, Some(9222), None, None, None).unwrap();
    assert_eq!(gecko_report.host_family, HostFamily::Gecko);
    assert_eq!(gecko_report.engine, "gecko");
    assert_eq!(gecko_report.routes[0].route, "gecko-bidi");
    assert!(gecko_report.launch_plan.is_some());

    let wk_blocked = mac_app(
        vec![],
        vec!["/System/Library/Frameworks/WebKit.framework/Versions/A/WebKit"],
        CodeSignSummary {
            signed: true,
            adhoc: false,
            hardened_runtime: true,
            ..CodeSignSummary::default()
        },
        empty.clone(),
    );
    let wk_report = classify_macos_bundle(&wk_blocked, Some(9222), None, None, None).unwrap();
    assert_eq!(wk_report.host_family, HostFamily::SystemWebview);
    assert_eq!(wk_report.engine, "wkwebview");
    assert!(wk_report.launch_plan.is_none());
    assert!(!wk_report.routes[0].supported);
    assert_eq!(wk_report.routes[1].route, "prepare-dev");
    assert!(
        wk_report.routes[1]
            .reason_codes
            .contains(&"compiled_embedded_assets")
    );

    let native = mac_app(
        vec![],
        vec!["/usr/lib/libSystem.B.dylib"],
        CodeSignSummary::default(),
        empty.clone(),
    );
    let err = classify_macos_bundle(&native, None, None, None, None).unwrap_err();
    assert_eq!(err.kind, ErrorKind::Unsupported);
    let _ = fs::remove_dir_all(&empty);
}

#[test]
fn classifies_webview2_directory_gecko_custom_chromium_and_jsc_suggestions() {
    let wv2 = temp_dir("wv2");
    fs::write(wv2.join("Sample.exe"), b"MZ").unwrap();
    fs::write(wv2.join("WebView2Loader.dll"), b"MZ").unwrap();
    let report = inspect_app(&wv2, Some(9333)).unwrap();
    assert_eq!(report.host_family, HostFamily::SystemWebview);
    assert_eq!(report.engine, "webview2");
    let wv2_route = report
        .routes
        .iter()
        .find(|r| r.route == "webview2")
        .unwrap();
    assert_eq!(
        wv2_route.supported,
        cfg!(all(target_os = "windows", target_arch = "x86_64"))
    );
    let prep_route = report
        .routes
        .iter()
        .find(|r| r.route == "prepare-dev")
        .unwrap();
    assert!(
        prep_route
            .reason_codes
            .contains(&"compiled_embedded_assets")
    );
    let plan = report.launch_plan.unwrap();
    assert!(plan.arguments.is_empty());
    assert_eq!(
        plan.environment
            .get("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS")
            .map(String::as_str),
        Some("--remote-debugging-port=9333 --remote-debugging-address=127.0.0.1")
    );
    let _ = fs::remove_dir_all(&wv2);

    let gecko_dir = temp_dir("gecko-dir");
    fs::write(gecko_dir.join("firefox.exe"), b"MZ").unwrap();
    fs::write(gecko_dir.join("xul.dll"), b"MZ").unwrap();
    let g_rep = inspect_app(&gecko_dir, Some(9555)).unwrap();
    assert_eq!(g_rep.host_family, HostFamily::Gecko);
    assert_eq!(g_rep.engine, "gecko");
    assert_eq!(g_rep.routes[0].route, "gecko-bidi");
    assert_eq!(
        g_rep
            .launch_plan
            .as_ref()
            .and_then(|p| p.environment.get("MOZ_REMOTE_ALLOW_SYSTEM_ACCESS"))
            .map(String::as_str),
        Some("1")
    );
    let _ = fs::remove_dir_all(&gecko_dir);

    let custom_dir = temp_dir("custom-chromium-dir");
    let mut engine_dll = vec![0u8; 70 * 1024];
    engine_dll[0..2].copy_from_slice(b"MZ");
    engine_dll[1024..1024 + b"remote-debugging-port".len()]
        .copy_from_slice(b"remote-debugging-port");
    engine_dll[2048..2048 + b"DevToolsActivePort".len()].copy_from_slice(b"DevToolsActivePort");
    fs::write(custom_dir.join("CustomBrowser.exe"), b"MZ").unwrap();
    fs::write(custom_dir.join("engine_core.dll"), &engine_dll).unwrap();
    let c_rep = inspect_app(&custom_dir, Some(9666)).unwrap();
    assert_eq!(c_rep.host_family, HostFamily::CustomChromium);
    assert_eq!(c_rep.engine, "chromium");
    assert!(c_rep.launch_plan.is_some());
    let _ = fs::remove_dir_all(&custom_dir);

    let jsc_dir = temp_dir("jsc-guidance");
    let app_dir = jsc_dir.join("resources/app");
    fs::create_dir_all(&app_dir).unwrap();
    fs::write(jsc_dir.join("Host.exe"), b"MZ").unwrap();
    fs::write(
        app_dir.join("package.json"),
        br#"{"name":"j","main":"main.jsc"}"#,
    )
    .unwrap();
    fs::write(app_dir.join("main.jsc"), [0xde, 0xad, 0xbe, 0xef]).unwrap();
    let j_rep = inspect_app(&jsc_dir, None).unwrap();
    let prep = j_rep
        .routes
        .iter()
        .find(|r| r.route == "prepare-dev")
        .unwrap();
    assert!(!prep.supported);
    assert!(prep.reason_codes.contains(&"v8_bytecode_entry"));
    assert!(prep.suggested_routes.contains(&"windows-v8"));
    let _ = fs::remove_dir_all(&jsc_dir);

    let native = temp_dir("native");
    fs::write(native.join("Plain.exe"), b"MZ").unwrap();
    assert_eq!(
        inspect_app(&native, None).unwrap_err().kind,
        ErrorKind::Unsupported
    );
    let _ = fs::remove_dir_all(&native);

    let win_esm = temp_dir("win-esm");
    let app_dir = win_esm.join("app-1.0.0/resources/app");
    fs::create_dir_all(&app_dir).unwrap();
    fs::write(win_esm.join("Update.exe"), b"MZ").unwrap();
    fs::write(win_esm.join("app-1.0.0/Sample.exe"), b"MZ").unwrap();
    fs::write(
        app_dir.join("package.json"),
        br#"{"name":"esm-app","type":"module","main":"main.mjs"}"#,
    )
    .unwrap();
    fs::write(app_dir.join("main.mjs"), b"export default {};").unwrap();
    let esm_report = inspect_app(&win_esm, Some(9444)).unwrap();
    assert_eq!(esm_report.host_family, HostFamily::Electron);
    assert_eq!(esm_report.executable.file_name().unwrap(), "Sample.exe");
    assert_eq!(esm_report.package.as_ref().unwrap().entry_kind, "esm");
    let prep = esm_report
        .routes
        .iter()
        .find(|r| r.route == "prepare-dev")
        .unwrap();
    assert!(
        !prep
            .blockers
            .iter()
            .any(|b| b.contains("Unsupported main entry kind"))
    );
    assert!(esm_report.routes.iter().any(|r| r.route == "windows-v8"));
    let _ = fs::remove_dir_all(&win_esm);

    let wv2_static = temp_dir("wv2-static-dir");
    let mut static_exe = vec![0u8; 4096];
    static_exe[0..2].copy_from_slice(b"MZ");
    static_exe[512..512 + WEBVIEW2_STATIC_MARKER_UTF16.len()]
        .copy_from_slice(WEBVIEW2_STATIC_MARKER_UTF16);
    fs::write(wv2_static.join("TauriStatic.exe"), &static_exe).unwrap();
    let wv2_s_rep = inspect_app(&wv2_static, Some(9334)).unwrap();
    assert_eq!(wv2_s_rep.host_family, HostFamily::SystemWebview);
    assert_eq!(wv2_s_rep.engine, "webview2");
    assert!(
        wv2_s_rep
            .detected_components
            .iter()
            .any(|c| c == "webview2-static-loader")
    );
    let _ = fs::remove_dir_all(&wv2_static);

    let ver_chrome = temp_dir("ver-chrome-dir");
    let app_dir = ver_chrome.join("Application");
    let ver_dir = app_dir.join("158.0.8127.109");
    let locales = ver_dir.join("AAA_Locales");
    fs::create_dir_all(&locales).unwrap();
    for idx in 0..550 {
        fs::write(locales.join(format!("l_{idx:04}.pak")), b"pak").unwrap();
    }
    fs::write(app_dir.join("chrome.exe"), b"MZ").unwrap();
    let mut chrome_dll = vec![0u8; 70 * 1024];
    chrome_dll[0..2].copy_from_slice(b"MZ");
    chrome_dll[1024..1024 + b"remote-debugging-port".len()]
        .copy_from_slice(b"remote-debugging-port");
    chrome_dll[2048..2048 + CHROMIUM_PORT_FILE_MARKER_UTF16.len()]
        .copy_from_slice(CHROMIUM_PORT_FILE_MARKER_UTF16);
    fs::write(ver_dir.join("chrome.dll"), &chrome_dll).unwrap();
    let ver_rep = inspect_app(&ver_chrome, Some(9667)).unwrap();
    assert_eq!(ver_rep.host_family, HostFamily::CustomChromium);
    assert_eq!(ver_rep.engine, "chromium");
    let _ = fs::remove_dir_all(&ver_chrome);
}
