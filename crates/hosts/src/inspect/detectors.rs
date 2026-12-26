use super::{
    HostFamily, InspectionReport,
    binary_scan::ElectronFuseState,
    evidence::{EvidenceSource, HostEvidence},
    launch_plan::{
        chromium_cdp_plan, custom_chromium_cdp_plan, gecko_bidi_plan, qtwebengine_cdp_plan,
        webview2_cdp_plan,
    },
    routes::{
        RouteAssessment, cdp_route, electron_prepare_route, gecko_bidi_route,
        macos_electron_routes, macos_wkwebview_routes, windows_v8_route, windows_webview2_routes,
    },
};
use crate::{
    LaunchPlan,
    asar_probe::{PackageSummary, probe_electron_package},
    fingerprint::{HostFingerprint, compute_exe_digest},
};
use injectra_core::{Error, ErrorKind, Result};

struct DetectionOutcome {
    host_family: HostFamily,
    engine: &'static str,
    detected_components: Vec<String>,
    package: Option<PackageSummary>,
    routes: Vec<RouteAssessment>,
    launch_plan: Option<LaunchPlan>,
}

impl DetectionOutcome {
    fn into_report(self, evidence: &HostEvidence<'_>) -> InspectionReport {
        let target_path = evidence.target_path();
        let platform_format = evidence.platform_format();
        let executable = evidence.executable();
        let alternate_executables = evidence.alternate_executables();
        let host_fingerprint = HostFingerprint::from_parts(
            platform_format,
            self.host_family,
            self.engine,
            &self.routes,
            self.package.as_ref(),
        );
        let exe_digest = compute_exe_digest(&executable).ok();
        InspectionReport {
            target_path,
            platform_format,
            executable,
            alternate_executables,
            host_family: self.host_family,
            engine: self.engine,
            detected_components: self.detected_components,
            package: self.package,
            host_fingerprint,
            exe_digest,
            routes: self.routes,
            launch_plan: self.launch_plan,
        }
    }
}

fn append_fuse_components(detected: &mut Vec<String>, fuse: ElectronFuseState) {
    if !fuse.found {
        return;
    }
    detected.push("electron-fuse".into());
    if fuse.asar_integrity == Some(true) {
        detected.push("electron-fuse:asar-integrity".into());
    }
    if fuse.only_load_asar == Some(true) {
        detected.push("electron-fuse:only-load-asar".into());
    }
    if fuse.node_cli_inspect == Some(false) {
        detected.push("electron-fuse:inspect-disabled".into());
    }
}

/// Strategy / Chain-of-Responsibility detector for one Web UI host family.
/// Adding a new host family implements this trait and appends to
/// [`HostDetectorRegistry`] without editing existing detectors (OCP).
trait HostDetector {
    fn detect(
        &self,
        evidence: &mut HostEvidence<'_>,
        port: Option<u16>,
    ) -> Option<DetectionOutcome>;
}

struct ElectronDetector;
struct NwjsDetector;
struct CefDetector;
struct QtWebEngineDetector;
struct GeckoDetector;
struct SystemWebviewDetector;
struct CustomChromiumDetector;

impl HostDetector for ElectronDetector {
    fn detect(
        &self,
        evidence: &mut HostEvidence<'_>,
        port: Option<u16>,
    ) -> Option<DetectionOutcome> {
        if evidence.is_macos() {
            let fw = evidence.macos_framework(
                "com.github.Electron.framework",
                "Electron Framework.framework",
            )?;
            let (dir_name, version) = (fw.dir_name.clone(), fw.version.clone());
            let (has_handle_scope, fuse) = evidence.macos_electron_markers();
            let EvidenceSource::MacOs { info, .. } = &evidence.source else {
                unreachable!()
            };
            let mut detected = vec![dir_name];
            if let Some(v) = version {
                detected.push(format!("electron-framework:{v}"));
            }
            append_fuse_components(&mut detected, fuse);
            let package = probe_electron_package(&info.resources_dir);
            let routes = macos_electron_routes(
                &info.codesign,
                has_handle_scope,
                &package,
                fuse.only_load_asar == Some(true),
            );
            return Some(DetectionOutcome {
                host_family: HostFamily::Electron,
                engine: "chromium",
                detected_components: detected,
                package: Some(package),
                routes,
                launch_plan: port.map(|p| chromium_cdp_plan(info.executable.clone(), p)),
            });
        }

        let fuse = evidence.directory_electron_fuse();
        let EvidenceSource::Directory { layout, index, .. } = &evidence.source else {
            return None;
        };
        if index.electron_resources.is_none() && !fuse.found {
            return None;
        }
        let mut detected = index.base_detected.clone();
        append_fuse_components(&mut detected, fuse);
        let package = index
            .electron_resources
            .as_deref()
            .map(probe_electron_package)
            .unwrap_or(PackageSummary {
                layout: "missing",
                main_entry: None,
                entry_kind: "missing",
            });
        let routes = vec![
            cdp_route(
                "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1",
            ),
            electron_prepare_route(&package, false, false, fuse.only_load_asar == Some(true)),
            windows_v8_route(layout.pe_arch),
        ];
        Some(DetectionOutcome {
            host_family: HostFamily::Electron,
            engine: "chromium",
            detected_components: detected,
            package: Some(package),
            routes,
            launch_plan: port.map(|p| chromium_cdp_plan(layout.executable.clone(), p)),
        })
    }
}

impl HostDetector for NwjsDetector {
    fn detect(
        &self,
        evidence: &mut HostEvidence<'_>,
        port: Option<u16>,
    ) -> Option<DetectionOutcome> {
        let (detected, executable) = match &evidence.source {
            EvidenceSource::MacOs { info, .. } => {
                let fw = evidence
                    .macos_framework("io.nwjs.nwjs.framework", "nwjs Framework.framework")?;
                (vec![fw.dir_name.clone()], info.executable.clone())
            }
            EvidenceSource::Directory { layout, index, .. } => {
                if !index.has_nw {
                    return None;
                }
                (index.base_detected.clone(), layout.executable.clone())
            }
        };
        Some(DetectionOutcome {
            host_family: HostFamily::Nwjs,
            engine: "chromium",
            detected_components: detected,
            package: None,
            routes: vec![cdp_route(
                "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1",
            )],
            launch_plan: port.map(|p| chromium_cdp_plan(executable, p)),
        })
    }
}

impl HostDetector for CefDetector {
    fn detect(
        &self,
        evidence: &mut HostEvidence<'_>,
        port: Option<u16>,
    ) -> Option<DetectionOutcome> {
        let (mut detected, executable, has_jcef, prereq) = match &evidence.source {
            EvidenceSource::MacOs { info, .. } => {
                let (component, has_jcef) = evidence.macos_cef_component()?;
                let prereq = if has_jcef {
                    "JCEF host: enable debugging via JVM property -Dide.browser.jcef.debug.port=<PORT> (or host registry) and attach via CDP once a JCEF view is initialized"
                } else {
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1; native-only startup views without an initialized CEF page will not appear in targets"
                };
                (vec![component], info.executable.clone(), has_jcef, prereq)
            }
            EvidenceSource::Directory { layout, index, .. } => {
                if !index.has_cef {
                    return None;
                }
                let prereq = if index.has_jcef {
                    "JCEF host: enable debugging via JVM property -Dide.browser.jcef.debug.port=<PORT> (or host registry) and attach via CDP once a JCEF view is initialized"
                } else {
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1; native-only startup windows without initialized CEF pages will not appear in targets"
                };
                (
                    index.base_detected.clone(),
                    layout.executable.clone(),
                    index.has_jcef,
                    prereq,
                )
            }
        };
        if has_jcef && !detected.iter().any(|c| c == "jcef") {
            detected.push("jcef".into());
        }
        let mut route = cdp_route(prereq);
        if has_jcef {
            route.reason_codes.push("jcef_jvm_debug_property");
        }
        Some(DetectionOutcome {
            host_family: HostFamily::Cef,
            engine: "chromium",
            detected_components: detected,
            package: None,
            routes: vec![route],
            launch_plan: if has_jcef {
                None
            } else {
                port.map(|p| chromium_cdp_plan(executable, p))
            },
        })
    }
}

impl HostDetector for QtWebEngineDetector {
    fn detect(
        &self,
        evidence: &mut HostEvidence<'_>,
        port: Option<u16>,
    ) -> Option<DetectionOutcome> {
        let (detected, executable) = match &evidence.source {
            EvidenceSource::MacOs { info, .. } => {
                let comp = evidence.macos_qtwebengine_component()?;
                (vec![comp], info.executable.clone())
            }
            EvidenceSource::Directory { layout, index, .. } => {
                if !index.has_qtwebengine {
                    return None;
                }
                (index.base_detected.clone(), layout.executable.clone())
            }
        };
        Some(DetectionOutcome {
            host_family: HostFamily::QtWebEngine,
            engine: "chromium",
            detected_components: detected,
            package: None,
            routes: vec![cdp_route(
                "Launch target with QTWEBENGINE_REMOTE_DEBUGGING=127.0.0.1:<PORT> and QTWEBENGINE_CHROMIUM_FLAGS=--remote-allow-origins=* (no Chromium CLI flags required)",
            )],
            launch_plan: port.map(|p| qtwebengine_cdp_plan(executable, p)),
        })
    }
}

impl HostDetector for GeckoDetector {
    fn detect(
        &self,
        evidence: &mut HostEvidence<'_>,
        port: Option<u16>,
    ) -> Option<DetectionOutcome> {
        let (detected, executable) = match &evidence.source {
            EvidenceSource::MacOs { info, .. } => {
                let is_gecko = info.bundle_path.join("Contents/MacOS/XUL").is_file()
                    || info
                        .linked_libraries
                        .iter()
                        .any(|lib| lib.ends_with("/XUL"));
                if !is_gecko {
                    return None;
                }
                (vec!["XUL".into()], info.executable.clone())
            }
            EvidenceSource::Directory { layout, index, .. } => {
                if !index.has_gecko {
                    return None;
                }
                (index.base_detected.clone(), layout.executable.clone())
            }
        };
        Some(DetectionOutcome {
            host_family: HostFamily::Gecko,
            engine: "gecko",
            detected_components: detected,
            package: None,
            routes: vec![gecko_bidi_route()],
            launch_plan: port.map(|p| gecko_bidi_plan(executable, p)),
        })
    }
}

impl HostDetector for SystemWebviewDetector {
    fn detect(
        &self,
        evidence: &mut HostEvidence<'_>,
        port: Option<u16>,
    ) -> Option<DetectionOutcome> {
        if let EvidenceSource::MacOs { info, .. } = &evidence.source {
            if !info
                .linked_libraries
                .iter()
                .any(|lib| lib.contains("WebKit.framework"))
            {
                return None;
            }
            return Some(DetectionOutcome {
                host_family: HostFamily::SystemWebview,
                engine: "wkwebview",
                detected_components: vec!["WebKit.framework".into()],
                package: None,
                routes: macos_wkwebview_routes(&info.codesign),
                launch_plan: None,
            });
        }

        let has_dll = matches!(
            &evidence.source,
            EvidenceSource::Directory { index, .. } if index.has_webview2_dll
        );
        let has_static = !has_dll && evidence.directory_webview2_static_loader();
        if !has_dll && !has_static {
            return None;
        }
        let EvidenceSource::Directory { layout, index, .. } = &evidence.source else {
            unreachable!()
        };
        let mut detected = index.base_detected.clone();
        if has_static {
            detected.push("webview2-static-loader".into());
        }
        Some(DetectionOutcome {
            host_family: HostFamily::SystemWebview,
            engine: "webview2",
            detected_components: detected,
            package: None,
            routes: windows_webview2_routes(),
            launch_plan: port.map(|p| webview2_cdp_plan(layout.executable.clone(), p)),
        })
    }
}

impl HostDetector for CustomChromiumDetector {
    fn detect(
        &self,
        evidence: &mut HostEvidence<'_>,
        port: Option<u16>,
    ) -> Option<DetectionOutcome> {
        let component = evidence.custom_chromium_component()?;
        match &evidence.source {
            EvidenceSource::MacOs { info, .. } => Some(DetectionOutcome {
                host_family: HostFamily::CustomChromium,
                engine: "chromium",
                detected_components: vec![component, "chromium-devtools-markers".into()],
                package: None,
                routes: vec![cdp_route(
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1 (Chromium 136+ browsers also require a non-default --user-data-dir) and verify an accessible page endpoint",
                )],
                launch_plan: port.map(|p| custom_chromium_cdp_plan(info.executable.clone(), p)),
            }),
            EvidenceSource::Directory { layout, index, .. } => {
                let mut detected = index.base_detected.clone();
                if !component.is_empty() {
                    detected.push(component);
                }
                detected.push("chromium-devtools-markers".into());
                let mut routes = vec![cdp_route(
                    "Launch target with --remote-debugging-port=<PORT> --remote-debugging-address=127.0.0.1 (Chromium 136+ browsers also require a non-default --user-data-dir)",
                )];
                if !injectra_platform_windows::find_v8_modules_in_layout(layout).is_empty() {
                    routes.push(windows_v8_route(layout.pe_arch));
                }
                Some(DetectionOutcome {
                    host_family: HostFamily::CustomChromium,
                    engine: "chromium",
                    detected_components: detected,
                    package: None,
                    routes,
                    launch_plan: port
                        .map(|p| custom_chromium_cdp_plan(layout.executable.clone(), p)),
                })
            }
        }
    }
}

pub(super) struct HostDetectorRegistry {
    detectors: Vec<Box<dyn HostDetector>>,
}

impl HostDetectorRegistry {
    pub(super) fn for_evidence(evidence: &HostEvidence<'_>) -> Self {
        let detectors: Vec<Box<dyn HostDetector>> = if evidence.is_macos() {
            vec![
                Box::new(ElectronDetector),
                Box::new(NwjsDetector),
                Box::new(CefDetector),
                Box::new(QtWebEngineDetector),
                Box::new(GeckoDetector),
                Box::new(CustomChromiumDetector),
                Box::new(SystemWebviewDetector),
            ]
        } else {
            vec![
                Box::new(ElectronDetector),
                Box::new(NwjsDetector),
                Box::new(CefDetector),
                Box::new(QtWebEngineDetector),
                Box::new(GeckoDetector),
                Box::new(SystemWebviewDetector),
                Box::new(CustomChromiumDetector),
            ]
        };
        Self { detectors }
    }

    pub(super) fn detect(
        &self,
        evidence: &mut HostEvidence<'_>,
        port: Option<u16>,
    ) -> Result<InspectionReport> {
        for detector in &self.detectors {
            if let Some(outcome) = detector.detect(evidence, port) {
                return Ok(outcome.into_report(evidence));
            }
        }
        let message = if evidence.is_macos() {
            "Unsupported: no recognized Web UI host architecture in .app bundle (native-only or heavily packed target)"
        } else {
            "Unsupported: no recognized Web UI host architecture in target path (native-only or heavily packed target)"
        };
        Err(Error::prepare(ErrorKind::Unsupported, message))
    }
}
