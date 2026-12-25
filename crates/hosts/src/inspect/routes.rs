use crate::asar_probe::PackageSummary;
use injectra_platform_macos::CodeSignSummary;
use injectra_platform_windows::pe::PeArch;
use serde::Serialize;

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

pub(super) fn dyld_gadget_blocker(codesign: &CodeSignSummary) -> Option<String> {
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

pub(super) fn cdp_route(prerequisite: &str) -> RouteAssessment {
    RouteAssessment {
        route: "cdp",
        supported: true,
        prerequisites: vec![prerequisite.into()],
        blockers: Vec::new(),
        reason_codes: Vec::new(),
        suggested_routes: Vec::new(),
    }
}

pub(super) fn gecko_bidi_route() -> RouteAssessment {
    RouteAssessment {
        route: "gecko-bidi",
        supported: true,
        prerequisites: vec![
            "Launch target with -no-remote -new-instance -profile <ISOLATED_DIR> --remote-debugging-port <PORT> and use --backend gecko-bidi --port <PORT>".into(),
        ],
        blockers: Vec::new(),
        reason_codes: Vec::new(),
        suggested_routes: Vec::new(),
    }
}

pub(super) fn electron_prepare_route(
    package: &PackageSummary,
    sandboxed: bool,
    macos_bundle: bool,
    only_load_asar: bool,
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
    } else if only_load_asar && package.layout != "asar" {
        blockers
            .push("Electron fuse OnlyLoadAppFromAsar blocks non-ASAR package preparation".into());
        reason_codes.push("electron_fuse_only_load_asar");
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

pub(super) fn windows_v8_route(pe_arch: Option<PeArch>) -> RouteAssessment {
    let mut blockers = Vec::new();
    let mut reason_codes = Vec::new();
    let mut suggested_routes = Vec::new();
    if !cfg!(target_os = "windows") {
        blockers.push("Windows V8 attach requires a Windows host".into());
        reason_codes.push("host_platform_mismatch");
    }
    if let Some(PeArch::Arm64) = pe_arch {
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

pub(super) fn macos_electron_routes(
    codesign: &CodeSignSummary,
    has_handle_scope: Option<bool>,
    package: &PackageSummary,
    only_load_asar: bool,
) -> Vec<RouteAssessment> {
    let mut gadget_blockers = Vec::new();
    let mut gadget_reasons = Vec::new();
    if let Some(blocker) = dyld_gadget_blocker(codesign) {
        gadget_blockers.push(blocker);
        gadget_reasons.push("hardened_runtime_blocks_dyld");
    }
    if has_handle_scope == Some(false) {
        gadget_blockers.push(
            "Electron framework lacks V8 HandleScope export (_ZN2v811HandleScopeC1EPNS_7IsolateE)"
                .into(),
        );
        gadget_reasons.push("missing_v8_handlescope_export");
    }
    let gadget_suggestions = if gadget_blockers.is_empty() {
        Vec::new()
    } else {
        vec!["cdp", "prepare-dev"]
    };
    vec![
        cdp_route(
            "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1 and verify an accessible page endpoint",
        ),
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
        electron_prepare_route(package, codesign.sandboxed, true, only_load_asar),
    ]
}

pub(super) fn macos_wkwebview_routes(codesign: &CodeSignSummary) -> Vec<RouteAssessment> {
    let blockers = dyld_gadget_blocker(codesign)
        .into_iter()
        .collect::<Vec<_>>();
    let reason_codes = if blockers.is_empty() {
        Vec::new()
    } else {
        vec!["hardened_runtime_blocks_dyld"]
    };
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
    ]
}

pub(super) fn windows_webview2_routes() -> Vec<RouteAssessment> {
    let wv2_supported = cfg!(all(target_os = "windows", target_arch = "x86_64"));
    vec![
        cdp_route(
            "Launch target with WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1",
        ),
        RouteAssessment {
            route: "webview2",
            supported: wv2_supported,
            prerequisites: vec![
                "Running Windows x64 host with EmbeddedBrowserWebView.dll loaded; attach via --backend webview2 --app <PATH> | --pid <PID> (no restart required)".into(),
            ],
            blockers: if wv2_supported {
                Vec::new()
            } else {
                vec!["Windows WebView2 COM backend requires a Windows x64 host".into()]
            },
            reason_codes: if wv2_supported {
                Vec::new()
            } else {
                vec!["host_platform_mismatch"]
            },
            suggested_routes: if wv2_supported {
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
    ]
}
