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
        alternate_executables: Vec::new(),
        framework_details: frameworks,
        nested_components: Vec::new(),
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
    assert!(ver_rep.launch_plan.as_ref().unwrap().note.contains("136+"));
    let _ = fs::remove_dir_all(&ver_chrome);
}

#[test]
fn classifies_qtwebengine_jcef_and_electron_fuse_bits() {
    let empty = temp_dir("qt-mac");
    let qt_mac = mac_app(
        vec![FrameworkInfo {
            dir_name: "QtWebEngineCore.framework".into(),
            bundle_id: Some("org.qt-project.QtWebEngineCore".into()),
            version: Some("6.8.1".into()),
            executable: None,
        }],
        vec![],
        CodeSignSummary::default(),
        empty.clone(),
    );
    let qt_rep = classify_macos_bundle(&qt_mac, Some(9445), None, None, None).unwrap();
    assert_eq!(qt_rep.host_family, HostFamily::QtWebEngine);
    assert_eq!(qt_rep.engine, "chromium");
    let qt_plan = qt_rep.launch_plan.unwrap();
    assert!(qt_plan.arguments.is_empty());
    assert_eq!(
        qt_plan
            .environment
            .get("QTWEBENGINE_REMOTE_DEBUGGING")
            .map(String::as_str),
        Some("127.0.0.1:9445")
    );
    assert_eq!(
        qt_plan
            .environment
            .get("QTWEBENGINE_CHROMIUM_FLAGS")
            .map(String::as_str),
        Some("--remote-allow-origins=*")
    );

    // macOS nested JCEF inside Contents/jbr/Contents/Home/lib/libjcef.dylib
    let mut jcef_mac = mac_app(vec![], vec![], CodeSignSummary::default(), empty.clone());
    jcef_mac.nested_components = vec![PathBuf::from(
        "/tmp/Test.app/Contents/jbr/Contents/Home/lib/libjcef.dylib",
    )];
    let jcef_rep = classify_macos_bundle(&jcef_mac, Some(9556), None, None, None).unwrap();
    assert_eq!(jcef_rep.host_family, HostFamily::Cef);
    assert!(jcef_rep.detected_components.iter().any(|c| c == "jcef"));
    assert!(
        jcef_rep.routes[0]
            .reason_codes
            .contains(&"jcef_jvm_debug_property")
    );
    assert!(
        jcef_rep.launch_plan.is_none(),
        "JCEF must not emit bogus Chromium CLI launch_plan"
    );
    let _ = fs::remove_dir_all(&empty);

    // Windows deep PyQt6 layout -> QtWebEngine
    let qt_win = temp_dir("qt-win");
    let deep_qt = qt_win.join("lib/python3/site-packages/PyQt6/Qt6/bin");
    fs::create_dir_all(&deep_qt).unwrap();
    fs::write(qt_win.join("AnkiLike.exe"), b"MZ").unwrap();
    fs::write(deep_qt.join("Qt6WebEngineCore.dll"), b"MZ").unwrap();
    let qt_win_rep = inspect_app(&qt_win, Some(9446)).unwrap();
    assert_eq!(qt_win_rep.host_family, HostFamily::QtWebEngine);
    assert_eq!(qt_win_rep.engine, "chromium");
    assert!(qt_win_rep.launch_plan.unwrap().arguments.is_empty());
    let _ = fs::remove_dir_all(&qt_win);

    // Windows JCEF jbr layout -> Cef + jcef marker
    let jcef_win = temp_dir("jcef-win");
    let jbr_bin = jcef_win.join("jbr/bin");
    fs::create_dir_all(&jbr_bin).unwrap();
    fs::write(jcef_win.join("idea64.exe"), b"MZ").unwrap();
    fs::write(jbr_bin.join("libcef.dll"), b"MZ").unwrap();
    fs::write(jbr_bin.join("jcef.dll"), b"MZ").unwrap();
    let jcef_win_rep = inspect_app(&jcef_win, None).unwrap();
    assert_eq!(jcef_win_rep.host_family, HostFamily::Cef);
    assert!(jcef_win_rep.detected_components.iter().any(|c| c == "jcef"));
    assert!(
        jcef_win_rep.routes[0]
            .reason_codes
            .contains(&"jcef_jvm_debug_property")
    );
    let _ = fs::remove_dir_all(&jcef_win);

    // PE Import table alone (no Qt6WebEngineCore.dll on disk) identifies QtWebEngine.
    let qt_pe_dir = temp_dir("qt-pe-import");
    let pe_bytes = build_minimal_pe64_importing("Qt6WebEngineCore.dll");
    fs::write(qt_pe_dir.join("ThinQtLauncher.exe"), &pe_bytes).unwrap();
    let qt_pe_rep = inspect_app(&qt_pe_dir, Some(9447)).unwrap();
    assert_eq!(qt_pe_rep.host_family, HostFamily::QtWebEngine);
    assert!(
        qt_pe_rep
            .detected_components
            .iter()
            .any(|c| c == "pe-import:Qt6WebEngineCore.dll")
    );
    let _ = fs::remove_dir_all(&qt_pe_dir);
}

#[test]
fn classifies_windows_bin_launcher_with_sibling_jbr_jcef_and_rejects_jcef_free_jbr() {
    use crate::{
        HostRecipe,
        acquire::{AcquisitionSpec, DataDirPolicy},
        fingerprint::FingerprintStatus,
    };

    // Positive: bin/idea64.exe + sibling ../jbr/bin/{jcef.dll,libcef.dll} even with >600 decoy files.
    let ide = temp_dir("win-bin-jbr-jcef");
    let bin_dir = ide.join("bin");
    let jbr_bin = ide.join("jbr/bin");
    let decoys = ide.join("a_plugins/lib");
    fs::create_dir_all(&bin_dir).unwrap();
    fs::create_dir_all(&jbr_bin).unwrap();
    fs::create_dir_all(&decoys).unwrap();
    for idx in 0..600 {
        fs::write(decoys.join(format!("decoy_{idx:04}.jar")), b"jar").unwrap();
    }
    let launcher = bin_dir.join("idea64.exe");
    fs::write(&launcher, b"MZ-idea").unwrap();
    fs::write(jbr_bin.join("jcef.dll"), b"MZ-jcef").unwrap();
    fs::write(jbr_bin.join("libcef.dll"), b"MZ-cef").unwrap();

    let rep = inspect_app(&launcher, Some(9557)).unwrap();
    assert_eq!(rep.host_family, HostFamily::Cef);
    assert_eq!(rep.engine, "chromium");
    assert_eq!(rep.executable.file_name().unwrap(), "idea64.exe");
    assert!(rep.detected_components.iter().any(|c| c == "jcef"));
    assert!(
        rep.routes[0]
            .reason_codes
            .contains(&"jcef_jvm_debug_property")
    );
    assert!(rep.launch_plan.is_none());

    let plan_err = crate::launch_plan(&launcher, 9557).unwrap_err();
    assert_eq!(plan_err.kind, ErrorKind::Unsupported);
    assert_eq!(plan_err.certainty, injectra_core::Certainty::NotExecuted);
    assert!(plan_err.to_string().contains("jcef_jvm_debug_property"));
    assert!(
        plan_err
            .to_string()
            .contains("-Dide.browser.jcef.debug.port=")
    );

    // IsolatedSandbox and allow_attach_running=false must fail closed for JCEF; extra args/env rejected too.
    let iso_err = HostRecipe::compile(
        &launcher,
        AcquisitionSpec::LoopbackCdp {
            data_policy: DataDirPolicy::IsolatedSandbox { dir: None },
            extra_args: Vec::new(),
            extra_env: std::collections::BTreeMap::new(),
            executable_override: None,
            wait_ms: 5000,
        },
    )
    .unwrap_err();
    assert_eq!(iso_err.kind, ErrorKind::Unsupported);
    assert!(iso_err.to_string().contains("jcef_jvm_debug_property"));

    let no_attach_err = HostRecipe::compile(
        &launcher,
        AcquisitionSpec::LoopbackCdp {
            data_policy: DataDirPolicy::UserProfile {
                allow_attach_running: false,
            },
            extra_args: Vec::new(),
            extra_env: std::collections::BTreeMap::new(),
            executable_override: None,
            wait_ms: 5000,
        },
    )
    .unwrap_err();
    assert_eq!(no_attach_err.kind, ErrorKind::Unsupported);

    let extra_arg_err = HostRecipe::compile(
        &launcher,
        AcquisitionSpec::LoopbackCdp {
            data_policy: DataDirPolicy::UserProfile {
                allow_attach_running: true,
            },
            extra_args: vec!["--foo".into()],
            extra_env: std::collections::BTreeMap::new(),
            executable_override: None,
            wait_ms: 5000,
        },
    )
    .unwrap_err();
    assert_eq!(extra_arg_err.kind, ErrorKind::InvalidInput);

    let recipe = HostRecipe::compile(
        &launcher,
        AcquisitionSpec::LoopbackCdp {
            data_policy: DataDirPolicy::UserProfile {
                allow_attach_running: true,
            },
            extra_args: Vec::new(),
            extra_env: std::collections::BTreeMap::new(),
            executable_override: None,
            wait_ms: 5000,
        },
    )
    .unwrap();
    let v = recipe.verify(None).unwrap();
    assert_eq!(v.status, FingerprintStatus::FastHit);
    assert!(!v.scanned_full_host);
    let _ = fs::remove_dir_all(&ide);

    // Negative: bin/studio64.exe + JCEF-free JBR (only Java stub jar, zero native CEF/JCEF binaries).
    let studio = temp_dir("win-bin-jbr-no-jcef");
    fs::create_dir_all(studio.join("bin")).unwrap();
    fs::create_dir_all(studio.join("jbr/bin")).unwrap();
    fs::create_dir_all(studio.join("lib")).unwrap();
    let studio_exe = studio.join("bin/studio64.exe");
    fs::write(&studio_exe, b"MZ-studio").unwrap();
    fs::write(studio.join("jbr/bin/java.dll"), b"MZ-java").unwrap();
    fs::write(studio.join("lib/intellij.libraries.jcef.jar"), b"PK").unwrap();

    let err = inspect_app(&studio_exe, None).unwrap_err();
    assert_eq!(err.kind, ErrorKind::Unsupported);
    let _ = fs::remove_dir_all(&studio);
}

#[cfg(target_os = "macos")]
#[test]
fn inspects_and_verifies_macos_wrapper_app_with_nested_helper_bundle() {
    use crate::{
        HostRecipe,
        acquire::{AcquisitionSpec, DataDirPolicy},
        fingerprint::FingerprintStatus,
    };
    use std::os::unix::fs::PermissionsExt;

    let root = temp_dir("mac-wrapper-nested");
    let outer = root.join("OuterWrapper.app");
    let outer_macos = outer.join("Contents/MacOS");
    let native_helper = outer.join("Contents/Helpers/AuxNative.app");
    let browser_helper = outer.join("Contents/Helpers/Embedded Browser.app");
    let browser_fw =
        browser_helper.join("Contents/Frameworks/Embedded Browser Framework.framework/Versions/A");
    fs::create_dir_all(&outer_macos).unwrap();
    fs::create_dir_all(native_helper.join("Contents/MacOS")).unwrap();
    fs::create_dir_all(browser_helper.join("Contents/MacOS")).unwrap();
    fs::create_dir_all(browser_fw.join("Resources")).unwrap();

    let plist = |exe: &str| {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleExecutable</key><string>{exe}</string></dict></plist>"#
        )
    };
    fs::write(outer.join("Contents/Info.plist"), plist("OuterWrapper")).unwrap();
    fs::write(
        native_helper.join("Contents/Info.plist"),
        plist("AuxNative"),
    )
    .unwrap();
    fs::write(
        browser_helper.join("Contents/Info.plist"),
        plist("Embedded Browser"),
    )
    .unwrap();
    fs::write(
        browser_fw.join("Resources/Info.plist"),
        plist("Embedded Browser Framework"),
    )
    .unwrap();
    std::os::unix::fs::symlink(
        "A",
        browser_helper
            .join("Contents/Frameworks/Embedded Browser Framework.framework/Versions/Current"),
    )
    .unwrap();

    for exe_path in [
        outer_macos.join("OuterWrapper"),
        native_helper.join("Contents/MacOS/AuxNative"),
        browser_helper.join("Contents/MacOS/Embedded Browser"),
    ] {
        fs::write(&exe_path, b"#!/bin/sh\n").unwrap();
        let mut perms = fs::metadata(&exe_path).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&exe_path, perms).unwrap();
    }

    let mut fw_bin = vec![0u8; 70 * 1024];
    fw_bin[1024..1024 + b"remote-debugging-port".len()].copy_from_slice(b"remote-debugging-port");
    fw_bin[2048..2048 + b"DevToolsActivePort".len()].copy_from_slice(b"DevToolsActivePort");
    fs::write(browser_fw.join("Embedded Browser Framework"), &fw_bin).unwrap();

    let report = inspect_app(&outer, Some(9777)).unwrap();
    assert_eq!(report.host_family, HostFamily::CustomChromium);
    assert_eq!(report.engine, "chromium");
    assert_eq!(report.target_path, outer.canonicalize().unwrap());
    assert_eq!(
        report.executable,
        browser_helper
            .join("Contents/MacOS/Embedded Browser")
            .canonicalize()
            .unwrap()
    );
    assert!(
        report
            .detected_components
            .iter()
            .any(|c| c == "nested-bundle:Contents/Helpers/Embedded Browser.app")
    );
    assert_eq!(
        report.launch_plan.as_ref().unwrap().executable,
        report.executable
    );

    let recipe = HostRecipe::compile(
        &outer,
        AcquisitionSpec::LoopbackCdp {
            data_policy: DataDirPolicy::UserProfile {
                allow_attach_running: true,
            },
            extra_args: Vec::new(),
            extra_env: std::collections::BTreeMap::new(),
            executable_override: None,
            wait_ms: 5000,
        },
    )
    .unwrap();
    let v1 = recipe.verify(None).unwrap();
    assert_eq!(v1.status, FingerprintStatus::FastHit);
    assert!(!v1.scanned_full_host);
    assert_eq!(v1.executable, report.executable);

    // Minor update to embedded browser executable triggers L2 Renewed.
    fs::write(
        browser_helper.join("Contents/MacOS/Embedded Browser"),
        b"#!/bin/sh\n# v2\n",
    )
    .unwrap();
    let v2 = recipe.verify(None).unwrap();
    assert_eq!(v2.status, FingerprintStatus::Renewed);
    assert!(v2.scanned_full_host);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn electron_fuse_only_load_asar_blocks_directory_prepare_route() {
    let dir = temp_dir("electron-fuse-only-asar");
    let app_dir = dir.join("resources/app");
    fs::create_dir_all(&app_dir).unwrap();
    fs::write(
        app_dir.join("package.json"),
        br#"{"name":"fused","main":"main.js"}"#,
    )
    .unwrap();
    fs::write(app_dir.join("main.js"), b"console.log('fused');").unwrap();

    // Sentinel + version=1 + len=6 + flags[5]='1' (OnlyLoadAppFromAsar enabled).
    let mut exe_bytes = vec![0u8; 256];
    let sentinel = b"dL7pKGdnNz796PbbjQWNKmHXBZaB9tsX";
    exe_bytes[32..32 + sentinel.len()].copy_from_slice(sentinel);
    let after = 32 + sentinel.len();
    exe_bytes[after] = 1;
    exe_bytes[after + 1] = 6;
    exe_bytes[after + 2..after + 8].copy_from_slice(b"000011");
    fs::write(dir.join("FusedApp.exe"), &exe_bytes).unwrap();

    let report = inspect_app(&dir, None).unwrap();
    assert_eq!(report.host_family, HostFamily::Electron);
    let prep = report
        .routes
        .iter()
        .find(|r| r.route == "prepare-dev")
        .unwrap();
    assert!(!prep.supported);
    assert!(
        prep.reason_codes.contains(&"electron_fuse_only_load_asar"),
        "reason_codes={:?}",
        prep.reason_codes
    );
    assert!(
        !report
            .host_fingerprint
            .supported_routes
            .iter()
            .any(|r| r == "prepare-dev")
    );
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(target_os = "macos")]
#[test]
fn macos_nested_electron_outer_wrapper_marks_prepare_dev_unsupported() {
    let root = temp_dir("nested-electron-wrapper");
    let outer = root.join("OuterWrapper.app");
    fs::create_dir_all(outer.join("Contents/MacOS")).unwrap();
    fs::write(
        outer.join("Contents/Info.plist"),
        r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleExecutable</key><string>OuterWrapper</string></dict></plist>"#,
    )
    .unwrap();
    fs::write(outer.join("Contents/MacOS/OuterWrapper"), b"#!/bin/sh\n").unwrap();

    let inner = outer.join("Contents/Helpers/InnerElectron.app");
    fs::create_dir_all(inner.join("Contents/MacOS")).unwrap();
    fs::create_dir_all(inner.join("Contents/Frameworks/Electron Framework.framework/Versions/A"))
        .unwrap();
    fs::create_dir_all(inner.join("Contents/Resources/app")).unwrap();
    fs::write(
        inner.join("Contents/Info.plist"),
        r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleExecutable</key><string>InnerElectron</string></dict></plist>"#,
    )
    .unwrap();
    fs::write(inner.join("Contents/MacOS/InnerElectron"), b"#!/bin/sh\n").unwrap();
    fs::write(
        inner
            .join("Contents/Frameworks/Electron Framework.framework/Versions/A/Electron Framework"),
        b"dummy-framework",
    )
    .unwrap();
    fs::write(
        inner.join("Contents/Resources/app/package.json"),
        br#"{"name":"inner","main":"main.js"}"#,
    )
    .unwrap();
    fs::write(
        inner.join("Contents/Resources/app/main.js"),
        b"console.log('inner');",
    )
    .unwrap();

    let report = inspect_app(&outer, Some(9222)).unwrap();
    assert_eq!(report.host_family, HostFamily::Electron);
    let prep = report
        .routes
        .iter()
        .find(|r| r.route == "prepare-dev")
        .unwrap();
    assert!(!prep.supported);
    assert!(prep.reason_codes.contains(&"nested_app_bundle"));
    assert!(
        !report
            .host_fingerprint
            .supported_routes
            .iter()
            .any(|r| r == "prepare-dev")
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(target_os = "macos")]
#[test]
fn macos_alias_app_file_never_falls_through_to_parent_directory() {
    let root = temp_dir("macos-alias-app");
    // Place unrelated Electron + WebView2 files in the same parent folder to simulate /Applications.
    let sibling_res = root.join("SiblingApp/resources");
    fs::create_dir_all(&sibling_res).unwrap();
    fs::write(sibling_res.join("app.asar"), b"placeholder").unwrap();
    fs::write(root.join("WebView2Loader.dll"), b"MZ").unwrap();

    let alias_app = root.join("AliasTarget.app");
    let mut alias_bytes = b"book\0\0\0\0mark\0\0\0\0".to_vec();
    alias_bytes.extend_from_slice(&[0u8; 936]);
    fs::write(&alias_app, &alias_bytes).unwrap();

    let err = inspect_app(&alias_app, Some(9222)).unwrap_err();
    assert_eq!(err.kind, injectra_core::ErrorKind::InvalidInput);
    let err_fast = crate::resolve_fast_executable(&alias_app).unwrap_err();
    assert_eq!(err_fast.kind, injectra_core::ErrorKind::InvalidInput);

    // Non-.app bookmark alias is also rejected on macOS.
    let raw_alias = root.join("PlainAlias");
    fs::write(&raw_alias, &alias_bytes).unwrap();
    assert_eq!(
        inspect_app(&raw_alias, None).unwrap_err().kind,
        injectra_core::ErrorKind::InvalidInput
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn classifies_utf8_static_webview2_loader_and_rejects_single_marker_decoy() {
    let root = temp_dir("utf8-wv2-static");

    // 1. Both narrow/UTF-8 markers in primary executable -> SystemWebview (webview2).
    let both_dir = root.join("BothMarkers");
    fs::create_dir_all(&both_dir).unwrap();
    let mut both_bin = vec![0u8; 70 * 1024];
    both_bin[0..2].copy_from_slice(b"MZ");
    both_bin[512..512 + b"EmbeddedBrowserWebView".len()].copy_from_slice(b"EmbeddedBrowserWebView");
    both_bin[1024..1024 + b"CreateCoreWebView2EnvironmentWithOptions".len()]
        .copy_from_slice(b"CreateCoreWebView2EnvironmentWithOptions");
    fs::write(both_dir.join("client.exe"), &both_bin).unwrap();
    let rep = inspect_app(&both_dir, Some(9444)).unwrap();
    assert_eq!(rep.host_family, HostFamily::SystemWebview);
    assert_eq!(rep.engine, "webview2");

    // 2. Only CreateCoreWebView2EnvironmentWithOptions (e.g. optional auth SDK) -> Unsupported.
    let api_only = root.join("ApiOnly");
    fs::create_dir_all(&api_only).unwrap();
    let mut api_bin = vec![0u8; 70 * 1024];
    api_bin[0..2].copy_from_slice(b"MZ");
    api_bin[1024..1024 + b"CreateCoreWebView2EnvironmentWithOptions".len()]
        .copy_from_slice(b"CreateCoreWebView2EnvironmentWithOptions");
    fs::write(api_only.join("native.exe"), &api_bin).unwrap();
    assert_eq!(
        inspect_app(&api_only, None).unwrap_err().kind,
        injectra_core::ErrorKind::Unsupported
    );

    // 3. Only ASCII EmbeddedBrowserWebView string (e.g. crash/diagnostic utility) -> Unsupported.
    let dll_only = root.join("DllOnly");
    fs::create_dir_all(&dll_only).unwrap();
    let mut dll_bin = vec![0u8; 70 * 1024];
    dll_bin[0..2].copy_from_slice(b"MZ");
    dll_bin[512..512 + b"EmbeddedBrowserWebView".len()].copy_from_slice(b"EmbeddedBrowserWebView");
    fs::write(dll_only.join("diag.exe"), &dll_bin).unwrap();
    assert_eq!(
        inspect_app(&dll_only, None).unwrap_err().kind,
        injectra_core::ErrorKind::Unsupported
    );

    let _ = fs::remove_dir_all(&root);
}

fn build_minimal_pe64_importing(dll_name: &str) -> Vec<u8> {
    let pe_off = 0x80usize;
    let opt_size = 240u16;
    let idata_rva = 0x4000u32;
    let idata_raw_off = 0x400u32;
    let mut idata = vec![0u8; 40];
    let name_rel = idata.len() as u32;
    idata[12..16].copy_from_slice(&(idata_rva + name_rel).to_le_bytes());
    idata[16..20].copy_from_slice(&1u32.to_le_bytes());
    idata.extend_from_slice(dll_name.as_bytes());
    idata.push(0);

    let mut img = vec![0u8; idata_raw_off as usize + idata.len()];
    img[0..2].copy_from_slice(b"MZ");
    img[0x3c..0x40].copy_from_slice(&(pe_off as u32).to_le_bytes());
    img[pe_off..pe_off + 4].copy_from_slice(b"PE\0\0");
    img[pe_off + 4..pe_off + 6].copy_from_slice(&0x8664u16.to_le_bytes());
    img[pe_off + 6..pe_off + 8].copy_from_slice(&1u16.to_le_bytes());
    img[pe_off + 20..pe_off + 22].copy_from_slice(&opt_size.to_le_bytes());
    let opt_off = pe_off + 24;
    img[opt_off..opt_off + 2].copy_from_slice(&0x20bu16.to_le_bytes());
    let dd_off = opt_off + 112;
    img[dd_off - 4..dd_off].copy_from_slice(&16u32.to_le_bytes());
    img[dd_off + 8..dd_off + 12].copy_from_slice(&idata_rva.to_le_bytes());
    img[dd_off + 12..dd_off + 16].copy_from_slice(&40u32.to_le_bytes());
    let sec_off = opt_off + usize::from(opt_size);
    img[sec_off..sec_off + 6].copy_from_slice(b".idata");
    img[sec_off + 8..sec_off + 12].copy_from_slice(&(idata.len() as u32).to_le_bytes());
    img[sec_off + 12..sec_off + 16].copy_from_slice(&idata_rva.to_le_bytes());
    img[sec_off + 16..sec_off + 20].copy_from_slice(&(idata.len() as u32).to_le_bytes());
    img[sec_off + 20..sec_off + 24].copy_from_slice(&idata_raw_off.to_le_bytes());
    img[idata_raw_off as usize..].copy_from_slice(&idata);
    img
}
