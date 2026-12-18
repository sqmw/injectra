//! Cross-host read-only architecture detection, route assessment and launch planning.
use crate::{
    LaunchPlan,
    asar_probe::{PackageSummary, probe_electron_package},
    fingerprint::{ExeDigest, HostFingerprint, compute_exe_digest},
};
use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_macos::{ApplicationInfo, CodeSignSummary};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

const ELECTRON_FUSE_V1: &[u8] = b"dL7pKGdnNz796PbbjQWNKmHXBZaB9tsX";
const ELECTRON_FUSE_V2: &[u8] = b"AGbevlPCksUGKNL8TSn7wGmJEuJsXb2A";
const HANDLE_SCOPE_SYMBOL: &[u8] = b"_ZN2v811HandleScopeC1EPNS_7IsolateE";
const CHROMIUM_SWITCH_MARKER: &[u8] = b"remote-debugging-port";
const CHROMIUM_PORT_FILE_MARKER: &[u8] = b"DevToolsActivePort";
const CHROMIUM_PORT_FILE_MARKER_UTF16: &[u8] =
    b"D\0e\0v\0T\0o\0o\0l\0s\0A\0c\0t\0i\0v\0e\0P\0o\0r\0t\0";
const WEBVIEW2_STATIC_MARKER_UTF16: &[u8] =
    b"E\0m\0b\0e\0d\0d\0e\0d\0B\0r\0o\0w\0s\0e\0r\0W\0e\0b\0V\0i\0e\0w\0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HostFamily {
    Electron,
    Nwjs,
    Cef,
    CustomChromium,
    Gecko,
    SystemWebview,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RouteAssessment {
    pub route: &'static str,
    pub supported: bool,
    pub prerequisites: Vec<String>,
    pub blockers: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reason_codes: Vec<&'static str>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suggested_routes: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InspectionReport {
    pub target_path: PathBuf,
    pub platform_format: &'static str,
    pub executable: PathBuf,
    pub host_family: HostFamily,
    pub engine: &'static str,
    pub detected_components: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<PackageSummary>,
    pub host_fingerprint: HostFingerprint,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exe_digest: Option<ExeDigest>,
    pub routes: Vec<RouteAssessment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launch_plan: Option<LaunchPlan>,
}

#[allow(clippy::too_many_arguments)]
fn build_inspection_report(
    target_path: PathBuf,
    platform_format: &'static str,
    executable: PathBuf,
    host_family: HostFamily,
    engine: &'static str,
    detected_components: Vec<String>,
    package: Option<PackageSummary>,
    routes: Vec<RouteAssessment>,
    launch_plan: Option<LaunchPlan>,
) -> InspectionReport {
    let host_fingerprint = HostFingerprint::from_parts(
        platform_format,
        host_family,
        engine,
        &routes,
        package.as_ref(),
    );
    let exe_digest = compute_exe_digest(&executable).ok();
    InspectionReport {
        target_path,
        platform_format,
        executable,
        host_family,
        engine,
        detected_components,
        package,
        host_fingerprint,
        exe_digest,
        routes,
        launch_plan,
    }
}

pub(crate) fn launch_plan_for_host(
    executable: PathBuf,
    host_family: HostFamily,
    engine: &str,
    port: u16,
) -> Result<LaunchPlan> {
    if port == 0 {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "debugging port must be nonzero",
        ));
    }
    match host_family {
        HostFamily::Gecko => Ok(gecko_bidi_plan(executable, port)),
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
        HostFamily::Electron | HostFamily::Nwjs | HostFamily::Cef | HostFamily::CustomChromium => {
            Ok(chromium_cdp_plan(executable, port))
        }
    }
}

pub(crate) fn chromium_cdp_plan(executable: PathBuf, port: u16) -> LaunchPlan {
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

fn gecko_bidi_plan(executable: PathBuf, port: u16) -> LaunchPlan {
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

fn webview2_cdp_plan(executable: PathBuf, port: u16) -> LaunchPlan {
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

fn find_subslice_bmh(haystack: &[u8], needle: &[u8]) -> bool {
    let m = needle.len();
    if m == 0 {
        return true;
    }
    if haystack.len() < m {
        return false;
    }
    let last = m - 1;
    let last_byte = needle[last];
    let mut shift = [m; 256];
    for (idx, &b) in needle[..last].iter().enumerate() {
        shift[usize::from(b)] = last - idx;
    }
    let mut i = 0usize;
    let limit = haystack.len() - m;
    while i <= limit {
        let end_byte = haystack[i + last];
        if end_byte == last_byte && &haystack[i..i + m] == needle {
            return true;
        }
        i += shift[usize::from(end_byte)];
    }
    false
}

fn scan_binary_markers(path: &Path, markers: &[&[u8]]) -> Vec<bool> {
    let mut found = vec![false; markers.len()];
    let Ok(mut file) = File::open(path) else {
        return found;
    };
    let overlap = markers.iter().map(|m| m.len()).max().unwrap_or(0);
    let chunk_size = 1024 * 1024;
    let mut buf = vec![0u8; chunk_size + overlap];
    let mut carry = 0usize;
    while let Ok(n) = file.read(&mut buf[carry..]) {
        if n == 0 {
            break;
        }
        let valid = carry + n;
        let window = &buf[..valid];
        for (idx, marker) in markers.iter().enumerate() {
            if !found[idx] && find_subslice_bmh(window, marker) {
                found[idx] = true;
            }
        }
        if found.iter().all(|&f| f) {
            break;
        }
        let keep = valid.min(overlap.saturating_sub(1));
        if keep > 0 {
            buf.copy_within(valid - keep..valid, 0);
        }
        carry = keep;
    }
    found
}

fn dyld_gadget_blocker(codesign: &CodeSignSummary) -> Option<String> {
    if codesign.signed
        && !codesign.adhoc
        && codesign.hardened_runtime
        && !codesign.get_task_allow
        && !(codesign.allow_dyld_env && codesign.disable_library_validation)
    {
        return Some(
            "Hardened Runtime without allow-dyld-environment-variables + disable-library-validation or get-task-allow blocks unsigned/third-party DYLD_INSERT_LIBRARIES".into(),
        );
    }
    None
}

fn electron_prepare_route(
    package: &PackageSummary,
    sandboxed: bool,
    macos_bundle: bool,
) -> RouteAssessment {
    let mut prerequisites = vec!["Optional preparation tools (make setup-preparation)".into()];
    if sandboxed {
        prerequisites.push(
            "App is sandboxed; derived copies require explicitly approved --data-mode shared"
                .into(),
        );
    }
    let mut blockers = Vec::new();
    let mut reason_codes = Vec::new();
    let runtime_suggestions = if macos_bundle {
        vec!["cdp", "electron-gadget"]
    } else {
        vec!["cdp", "windows-v8"]
    };
    if macos_bundle {
        if !(cfg!(target_os = "macos") && cfg!(target_arch = "aarch64")) {
            blockers.push("macOS .app preparation requires macOS Apple Silicon host".into());
            reason_codes.push("host_platform_mismatch");
        }
    } else if !(cfg!(target_os = "windows")
        && (cfg!(target_arch = "x86_64") || cfg!(target_arch = "x86")))
    {
        blockers.push("Windows Electron preparation requires a Windows x64/x86 host".into());
        reason_codes.push("host_platform_mismatch");
    }
    if !matches!(package.layout, "asar" | "directory" | "nested-asar") {
        blockers.push(format!("Unsupported package layout: {}", package.layout));
        reason_codes.push("unsupported_package_layout");
    }
    if !matches!(package.entry_kind, "commonjs" | "commonjs-delegate" | "esm") {
        blockers.push(format!(
            "Unsupported main entry kind: {}",
            package.entry_kind
        ));
        reason_codes.push(if package.entry_kind == "bytecode-or-packed" {
            "v8_bytecode_entry"
        } else {
            "unsupported_entry_kind"
        });
    }
    let suggested_routes = if blockers.is_empty() {
        Vec::new()
    } else {
        runtime_suggestions
    };
    RouteAssessment {
        route: "prepare-dev",
        supported: blockers.is_empty(),
        prerequisites,
        blockers,
        reason_codes,
        suggested_routes,
    }
}

fn windows_v8_route(pe_arch: Option<injectra_platform_windows::pe::PeArch>) -> RouteAssessment {
    let mut blockers = Vec::new();
    let mut reason_codes = Vec::new();
    let mut suggested_routes = Vec::new();
    if !cfg!(target_os = "windows") {
        blockers.push("Windows V8 attach requires a Windows host".into());
        reason_codes.push("host_platform_mismatch");
    }
    if let Some(injectra_platform_windows::pe::PeArch::Arm64) = pe_arch {
        blockers.push("Windows V8 MSVC ABI attach currently supports x64 and x86 only".into());
        reason_codes.push("unsupported_pe_arch");
        suggested_routes = vec!["cdp", "prepare-dev"];
    }
    RouteAssessment {
        route: "windows-v8",
        supported: blockers.is_empty(),
        prerequisites: vec![
            "Optional Python/Frida environment (INJECTRA_FRIDA_PYTHON)".into(),
            "Running target discoverable via --app or --pid (exported MSVC V8 symbols, x64/x86)"
                .into(),
        ],
        blockers,
        reason_codes,
        suggested_routes,
    }
}

pub(crate) fn classify_macos_bundle(
    info: &ApplicationInfo,
    port: Option<u16>,
    has_handle_scope: Option<bool>,
    has_electron_fuse: Option<bool>,
    custom_chromium_component: Option<String>,
) -> Result<InspectionReport> {
    let mut detected = Vec::new();
    if let Some(fw) = info.framework_details.iter().find(|f| {
        f.bundle_id.as_deref() == Some("com.github.Electron.framework")
            || f.dir_name == "Electron Framework.framework"
    }) {
        detected.push(fw.dir_name.clone());
        if let Some(v) = &fw.version {
            detected.push(format!("electron-framework:{v}"));
        }
        if has_electron_fuse == Some(true) {
            detected.push("electron-fuse".into());
        }
        let package = probe_electron_package(&info.resources_dir);
        let mut gadget_blockers = Vec::new();
        let mut gadget_reasons = Vec::new();
        if let Some(blocker) = dyld_gadget_blocker(&info.codesign) {
            gadget_blockers.push(blocker);
            gadget_reasons.push("hardened_runtime_blocks_dyld");
        }
        if has_handle_scope == Some(false) {
            gadget_blockers.push(
                "Electron framework lacks V8 HandleScope export (_ZN2v811HandleScopeC1EPNS_7IsolateE)".into(),
            );
            gadget_reasons.push("missing_v8_handlescope_export");
        }
        let gadget_suggestions = if gadget_blockers.is_empty() {
            Vec::new()
        } else {
            vec!["cdp", "prepare-dev"]
        };
        let routes = vec![
            RouteAssessment {
                route: "cdp",
                supported: true,
                prerequisites: vec![
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1 and verify an accessible page endpoint".into(),
                ],
                blockers: Vec::new(),
                reason_codes: Vec::new(),
                suggested_routes: Vec::new(),
            },
            RouteAssessment {
                route: "electron-gadget",
                supported: gadget_blockers.is_empty(),
                prerequisites: vec![
                    "Optional Python/Frida environment (make setup-frida)".into(),
                    "Compatible FridaGadget.dylib (make setup-gadget)".into(),
                ],
                blockers: gadget_blockers,
                reason_codes: gadget_reasons,
                suggested_routes: gadget_suggestions,
            },
            electron_prepare_route(&package, info.codesign.sandboxed, true),
        ];
        return Ok(build_inspection_report(
            info.bundle_path.clone(),
            "macos-app",
            info.executable.clone(),
            HostFamily::Electron,
            "chromium",
            detected,
            Some(package),
            routes,
            port.map(|p| chromium_cdp_plan(info.executable.clone(), p)),
        ));
    }

    if let Some(fw) = info.framework_details.iter().find(|f| {
        f.bundle_id.as_deref() == Some("io.nwjs.nwjs.framework")
            || f.dir_name == "nwjs Framework.framework"
    }) {
        detected.push(fw.dir_name.clone());
        return Ok(build_inspection_report(
            info.bundle_path.clone(),
            "macos-app",
            info.executable.clone(),
            HostFamily::Nwjs,
            "chromium",
            detected,
            None,
            vec![RouteAssessment {
                route: "cdp",
                supported: true,
                prerequisites: vec![
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1".into(),
                ],
                blockers: Vec::new(),
                reason_codes: Vec::new(),
                suggested_routes: Vec::new(),
            }],
            port.map(|p| chromium_cdp_plan(info.executable.clone(), p)),
        ));
    }

    if let Some(fw) = info.framework_details.iter().find(|f| {
        f.bundle_id.as_deref() == Some("org.cef.framework")
            || f.dir_name == "Chromium Embedded Framework.framework"
    }) {
        detected.push(fw.dir_name.clone());
        return Ok(build_inspection_report(
            info.bundle_path.clone(),
            "macos-app",
            info.executable.clone(),
            HostFamily::Cef,
            "chromium",
            detected,
            None,
            vec![RouteAssessment {
                route: "cdp",
                supported: true,
                prerequisites: vec![
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1; native-only startup views without an initialized CEF page will not appear in targets".into(),
                ],
                blockers: Vec::new(),
                reason_codes: Vec::new(),
                suggested_routes: Vec::new(),
            }],
            port.map(|p| chromium_cdp_plan(info.executable.clone(), p)),
        ));
    }

    if info.bundle_path.join("Contents/MacOS/XUL").is_file()
        || info
            .linked_libraries
            .iter()
            .any(|lib| lib.ends_with("/XUL"))
    {
        detected.push("XUL".into());
        return Ok(build_inspection_report(
            info.bundle_path.clone(),
            "macos-app",
            info.executable.clone(),
            HostFamily::Gecko,
            "gecko",
            detected,
            None,
            vec![RouteAssessment {
                route: "gecko-bidi",
                supported: true,
                prerequisites: vec![
                    "Launch target with -no-remote -new-instance -profile <ISOLATED_DIR> --remote-debugging-port <PORT> and use --backend gecko-bidi --port <PORT>".into(),
                ],
                blockers: Vec::new(),
                reason_codes: Vec::new(),
                suggested_routes: Vec::new(),
            }],
            port.map(|p| gecko_bidi_plan(info.executable.clone(), p)),
        ));
    }

    if let Some(comp) = custom_chromium_component {
        detected.push(comp);
        detected.push("chromium-devtools-markers".into());
        return Ok(build_inspection_report(
            info.bundle_path.clone(),
            "macos-app",
            info.executable.clone(),
            HostFamily::CustomChromium,
            "chromium",
            detected,
            None,
            vec![RouteAssessment {
                route: "cdp",
                supported: true,
                prerequisites: vec![
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1 and verify an accessible page endpoint".into(),
                ],
                blockers: Vec::new(),
                reason_codes: Vec::new(),
                suggested_routes: Vec::new(),
            }],
            port.map(|p| chromium_cdp_plan(info.executable.clone(), p)),
        ));
    }

    if info
        .linked_libraries
        .iter()
        .any(|lib| lib.contains("WebKit.framework"))
    {
        detected.push("WebKit.framework".into());
        let blockers = dyld_gadget_blocker(&info.codesign)
            .into_iter()
            .collect::<Vec<_>>();
        let reason_codes = if blockers.is_empty() {
            Vec::new()
        } else {
            vec!["hardened_runtime_blocks_dyld"]
        };
        return Ok(build_inspection_report(
            info.bundle_path.clone(),
            "macos-app",
            info.executable.clone(),
            HostFamily::SystemWebview,
            "wkwebview",
            detected,
            None,
            vec![
                RouteAssessment {
                    route: "webkit",
                    supported: blockers.is_empty(),
                    prerequisites: vec![
                        "Optional Python/Frida environment (make setup-frida)".into(),
                        "Compatible FridaGadget.dylib (make setup-gadget)".into(),
                    ],
                    blockers,
                    reason_codes,
                    suggested_routes: Vec::new(),
                },
                RouteAssessment {
                    route: "prepare-dev",
                    supported: false,
                    prerequisites: Vec::new(),
                    blockers: vec![
                        "System WebView hosts embed compiled frontend assets without an Electron JS bootstrap layer".into(),
                    ],
                    reason_codes: vec!["compiled_embedded_assets"],
                    suggested_routes: vec!["webkit"],
                },
            ],
            None,
        ));
    }

    Err(Error::prepare(
        ErrorKind::Unsupported,
        "Unsupported: no recognized Web UI host architecture in .app bundle (native-only or heavily packed target)",
    ))
}

fn classify_directory_or_executable(path: &Path, port: Option<u16>) -> Result<InspectionReport> {
    let layout = injectra_platform_windows::inspect_layout(path)?;
    let executable = layout.executable;

    let mut detected = Vec::new();
    if let Some(arch) = layout.pe_arch {
        detected.push(format!("pe-{}", arch.as_str()));
    }
    if !layout.asar_integrity.is_empty() {
        detected.push("pe-asar-integrity".into());
    }

    let mut has_nw = false;
    let mut has_cef = false;
    let mut has_gecko = false;
    let mut has_webview2 = false;
    let electron_resources = layout.resources_dirs.first().cloned();

    for file in &layout.component_files {
        let name = file
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if name.eq_ignore_ascii_case("nw.dll") || name == "libnw.so" {
            has_nw = true;
            if !detected.iter().any(|d| d == name) {
                detected.push(name.to_owned());
            }
        } else if name.eq_ignore_ascii_case("libcef.dll") || name == "libcef.so" {
            has_cef = true;
            if !detected.iter().any(|d| d == name) {
                detected.push(name.to_owned());
            }
        } else if name.eq_ignore_ascii_case("xul.dll") || name == "libxul.so" {
            has_gecko = true;
            if !detected.iter().any(|d| d == name) {
                detected.push(name.to_owned());
            }
        } else if name.eq_ignore_ascii_case("WebView2Loader.dll") {
            has_webview2 = true;
            if !detected.iter().any(|d| d == name) {
                detected.push(name.to_owned());
            }
        } else if name == "app.asar" && !detected.iter().any(|d| d == "app.asar") {
            detected.push("app.asar".into());
        } else if name == "package.json"
            && file
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                == Some("app")
            && !detected.iter().any(|d| d == "app/package.json")
        {
            detected.push("app/package.json".into());
        }
    }

    let exe_markers = scan_binary_markers(&executable, &[ELECTRON_FUSE_V1, ELECTRON_FUSE_V2]);
    let has_electron_fuse = exe_markers.iter().any(|&found| found);
    if has_electron_fuse {
        detected.push("electron-fuse".into());
    }

    let platform_format = if path.is_file() {
        "executable"
    } else {
        "directory"
    };

    if electron_resources.is_some() || has_electron_fuse {
        let package = electron_resources
            .as_deref()
            .map(probe_electron_package)
            .unwrap_or(PackageSummary {
                layout: "missing",
                main_entry: None,
                entry_kind: "missing",
            });
        let routes = vec![
            RouteAssessment {
                route: "cdp",
                supported: true,
                prerequisites: vec![
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1".into(),
                ],
                blockers: Vec::new(),
                reason_codes: Vec::new(),
                suggested_routes: Vec::new(),
            },
            electron_prepare_route(&package, false, false),
            windows_v8_route(layout.pe_arch),
        ];
        return Ok(build_inspection_report(
            path.to_path_buf(),
            platform_format,
            executable.clone(),
            HostFamily::Electron,
            "chromium",
            detected,
            Some(package),
            routes,
            port.map(|p| chromium_cdp_plan(executable, p)),
        ));
    }

    if has_nw {
        return Ok(build_inspection_report(
            path.to_path_buf(),
            platform_format,
            executable.clone(),
            HostFamily::Nwjs,
            "chromium",
            detected,
            None,
            vec![RouteAssessment {
                route: "cdp",
                supported: true,
                prerequisites: vec![
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1".into(),
                ],
                blockers: Vec::new(),
                reason_codes: Vec::new(),
                suggested_routes: Vec::new(),
            }],
            port.map(|p| chromium_cdp_plan(executable, p)),
        ));
    }

    if has_cef {
        return Ok(build_inspection_report(
            path.to_path_buf(),
            platform_format,
            executable.clone(),
            HostFamily::Cef,
            "chromium",
            detected,
            None,
            vec![RouteAssessment {
                route: "cdp",
                supported: true,
                prerequisites: vec![
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1; native-only startup windows without initialized CEF pages will not appear in targets".into(),
                ],
                blockers: Vec::new(),
                reason_codes: Vec::new(),
                suggested_routes: Vec::new(),
            }],
            port.map(|p| chromium_cdp_plan(executable, p)),
        ));
    }

    if has_gecko {
        return Ok(build_inspection_report(
            path.to_path_buf(),
            platform_format,
            executable.clone(),
            HostFamily::Gecko,
            "gecko",
            detected,
            None,
            vec![RouteAssessment {
                route: "gecko-bidi",
                supported: true,
                prerequisites: vec![
                    "Launch target with -no-remote -new-instance -profile <ISOLATED_DIR> --remote-debugging-port <PORT> and use --backend gecko-bidi --port <PORT>".into(),
                ],
                blockers: Vec::new(),
                reason_codes: Vec::new(),
                suggested_routes: Vec::new(),
            }],
            port.map(|p| gecko_bidi_plan(executable, p)),
        ));
    }

    if !has_webview2 {
        let mut wv2_exes = vec![executable.clone()];
        for candidate in &layout.component_files {
            if candidate != &executable
                && candidate.parent() == Some(layout.component_dir.as_path())
                && candidate
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
                && !injectra_platform_windows::is_auxiliary_exe_path(candidate)
            {
                wv2_exes.push(candidate.clone());
            }
        }
        for wv2_exe in wv2_exes {
            if scan_binary_markers(&wv2_exe, &[WEBVIEW2_STATIC_MARKER_UTF16])[0] {
                has_webview2 = true;
                detected.push("webview2-static-loader".into());
                break;
            }
        }
    }

    if has_webview2 {
        return Ok(build_inspection_report(
            path.to_path_buf(),
            platform_format,
            executable.clone(),
            HostFamily::SystemWebview,
            "webview2",
            detected,
            None,
            vec![
                RouteAssessment {
                    route: "cdp",
                    supported: true,
                    prerequisites: vec![
                        "Launch target with WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1".into(),
                    ],
                    blockers: Vec::new(),
                    reason_codes: Vec::new(),
                    suggested_routes: Vec::new(),
                },
                RouteAssessment {
                    route: "webview2",
                    supported: cfg!(all(target_os = "windows", target_arch = "x86_64")),
                    prerequisites: vec![
                        "Running Windows x64 host with EmbeddedBrowserWebView.dll loaded; attach via --backend webview2 --app <PATH> | --pid <PID> (no restart required)".into(),
                    ],
                    blockers: if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
                        Vec::new()
                    } else {
                        vec!["Windows WebView2 COM backend requires a Windows x64 host".into()]
                    },
                    reason_codes: if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
                        Vec::new()
                    } else {
                        vec!["host_platform_mismatch"]
                    },
                    suggested_routes: if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
                        Vec::new()
                    } else {
                        vec!["cdp"]
                    },
                },
                RouteAssessment {
                    route: "prepare-dev",
                    supported: false,
                    prerequisites: Vec::new(),
                    blockers: vec![
                        "System WebView2 hosts embed compiled frontend assets without an Electron JS bootstrap layer".into(),
                    ],
                    reason_codes: vec!["compiled_embedded_assets"],
                    suggested_routes: vec!["cdp"],
                },
            ],
            port.map(|p| webview2_cdp_plan(executable, p)),
        ));
    }

    let mut dlls: Vec<(u64, &PathBuf)> = layout
        .component_files
        .iter()
        .filter(|p| {
            p.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("dll"))
        })
        .filter_map(|p| {
            let len = std::fs::metadata(p).ok()?.len();
            (len >= 64 * 1024).then_some((len, p))
        })
        .collect();
    dlls.sort_by_key(|b| std::cmp::Reverse(b.0));
    let mut scan_targets = vec![executable.clone()];
    scan_targets.extend(dlls.into_iter().take(12).map(|(_, p)| p.clone()));
    for candidate in scan_targets {
        let hits = scan_binary_markers(
            &candidate,
            &[
                CHROMIUM_SWITCH_MARKER,
                CHROMIUM_PORT_FILE_MARKER,
                CHROMIUM_PORT_FILE_MARKER_UTF16,
            ],
        );
        if hits[0] && (hits[1] || hits[2]) {
            if let Some(name) = candidate.file_name().and_then(|s| s.to_str()) {
                detected.push(name.to_owned());
            }
            detected.push("chromium-devtools-markers".into());
            let mut routes = vec![RouteAssessment {
                route: "cdp",
                supported: true,
                prerequisites: vec![
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1".into(),
                ],
                blockers: Vec::new(),
                reason_codes: Vec::new(),
                suggested_routes: Vec::new(),
            }];
            if injectra_platform_windows::find_v8_modules(path).is_ok_and(|mods| !mods.is_empty()) {
                routes.push(windows_v8_route(layout.pe_arch));
            }
            return Ok(build_inspection_report(
                path.to_path_buf(),
                platform_format,
                executable.clone(),
                HostFamily::CustomChromium,
                "chromium",
                detected,
                None,
                routes,
                port.map(|p| chromium_cdp_plan(executable, p)),
            ));
        }
    }

    Err(Error::prepare(
        ErrorKind::Unsupported,
        "Unsupported: no recognized Web UI host architecture in target path (native-only or heavily packed target)",
    ))
}

pub fn inspect_app(path: &Path, port: Option<u16>) -> Result<InspectionReport> {
    if port == Some(0) {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "debugging port must be nonzero",
        ));
    }
    let canonical = injectra_platform_windows::normalize_canonical_path(path)?;
    if cfg!(target_os = "macos") && canonical.extension().and_then(|s| s.to_str()) == Some("app") {
        let info = injectra_platform_macos::inspect_app(&canonical)?;
        let electron_fw_exe = info
            .framework_details
            .iter()
            .find(|f| {
                f.bundle_id.as_deref() == Some("com.github.Electron.framework")
                    || f.dir_name == "Electron Framework.framework"
            })
            .and_then(|f| f.executable.as_deref());
        let (has_handle_scope, has_fuse) = if let Some(fw_exe) = electron_fw_exe {
            let markers = scan_binary_markers(
                fw_exe,
                &[HANDLE_SCOPE_SYMBOL, ELECTRON_FUSE_V1, ELECTRON_FUSE_V2],
            );
            (Some(markers[0]), Some(markers[1] || markers[2]))
        } else {
            (None, None)
        };
        let has_known_family = electron_fw_exe.is_some()
            || info.framework_details.iter().any(|f| {
                f.bundle_id.as_deref() == Some("io.nwjs.nwjs.framework")
                    || f.dir_name == "nwjs Framework.framework"
                    || f.bundle_id.as_deref() == Some("org.cef.framework")
                    || f.dir_name == "Chromium Embedded Framework.framework"
            })
            || info.bundle_path.join("Contents/MacOS/XUL").is_file()
            || info
                .linked_libraries
                .iter()
                .any(|lib| lib.ends_with("/XUL"));
        let mut custom_chromium_component = None;
        if !has_known_family {
            for fw in &info.framework_details {
                if let Some(exe) = fw.executable.as_deref() {
                    let hits = scan_binary_markers(
                        exe,
                        &[CHROMIUM_SWITCH_MARKER, CHROMIUM_PORT_FILE_MARKER],
                    );
                    if hits[0] && hits[1] {
                        custom_chromium_component = Some(fw.dir_name.clone());
                        break;
                    }
                }
            }
            if custom_chromium_component.is_none() {
                let hits = scan_binary_markers(
                    &info.executable,
                    &[CHROMIUM_SWITCH_MARKER, CHROMIUM_PORT_FILE_MARKER],
                );
                if hits[0] && hits[1] {
                    custom_chromium_component = info
                        .executable
                        .file_name()
                        .and_then(|s| s.to_str())
                        .map(str::to_owned);
                }
            }
        }
        return classify_macos_bundle(
            &info,
            port,
            has_handle_scope,
            has_fuse,
            custom_chromium_component,
        );
    }
    classify_directory_or_executable(&canonical, port)
}

#[cfg(test)]
mod tests {
    use super::*;
    use injectra_platform_macos::FrameworkInfo;
    use std::fs;

    fn mac_app(
        frameworks: Vec<FrameworkInfo>,
        linked_libraries: Vec<&str>,
        codesign: CodeSignSummary,
        resources_dir: PathBuf,
    ) -> ApplicationInfo {
        ApplicationInfo {
            bundle_path: PathBuf::from("/tmp/Test.app"),
            executable: PathBuf::from("/tmp/Test.app/Contents/MacOS/Test"),
            bundle_id: Some("io.test.app".into()),
            version: Some("1.0.0".into()),
            frameworks: frameworks
                .iter()
                .map(|f| f.dir_name.clone().into())
                .collect(),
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
}
