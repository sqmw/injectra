use super::binary_scan::{
    CHROMIUM_PORT_FILE_MARKER, CHROMIUM_PORT_FILE_MARKER_UTF16, CHROMIUM_SWITCH_MARKER,
    ElectronFuseState, HANDLE_SCOPE_SYMBOL, WEBVIEW2_CREATE_ENV_ASCII,
    WEBVIEW2_STATIC_MARKER_ASCII, WEBVIEW2_STATIC_MARKER_UTF16, scan_binary_markers,
    scan_electron_fuses,
};
use injectra_platform_macos::{ApplicationInfo, FrameworkInfo};
use injectra_platform_windows::WindowsAppLayout;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct MacOsOverrides {
    pub(super) has_handle_scope: Option<bool>,
    pub(super) has_electron_fuse: Option<bool>,
    pub(super) custom_chromium_component: Option<Option<String>>,
}

pub(super) struct DirectoryIndex {
    pub(super) base_detected: Vec<String>,
    pub(super) has_nw: bool,
    pub(super) has_cef: bool,
    pub(super) has_jcef: bool,
    pub(super) has_qtwebengine: bool,
    pub(super) has_gecko: bool,
    pub(super) has_webview2_dll: bool,
    pub(super) electron_resources: Option<PathBuf>,
}

pub(super) enum EvidenceSource<'a> {
    MacOs {
        info: &'a ApplicationInfo,
        overrides: MacOsOverrides,
        electron_markers: Option<(Option<bool>, ElectronFuseState)>,
        custom_chromium: Option<Option<String>>,
    },
    Directory {
        target_path: &'a Path,
        layout: &'a WindowsAppLayout,
        index: DirectoryIndex,
        exe_fuse: Option<ElectronFuseState>,
        webview2_static: Option<bool>,
        custom_chromium: Option<Option<String>>,
    },
}

pub(super) struct HostEvidence<'a> {
    pub(super) source: EvidenceSource<'a>,
}

impl<'a> HostEvidence<'a> {
    pub(super) fn from_macos(info: &'a ApplicationInfo) -> Self {
        Self {
            source: EvidenceSource::MacOs {
                info,
                overrides: MacOsOverrides::default(),
                electron_markers: None,
                custom_chromium: None,
            },
        }
    }

    #[cfg(test)]
    pub(super) fn from_macos_with_overrides(
        info: &'a ApplicationInfo,
        has_handle_scope: Option<bool>,
        has_electron_fuse: Option<bool>,
        custom_chromium_component: Option<String>,
    ) -> Self {
        Self {
            source: EvidenceSource::MacOs {
                info,
                overrides: MacOsOverrides {
                    has_handle_scope,
                    has_electron_fuse,
                    custom_chromium_component: Some(custom_chromium_component),
                },
                electron_markers: None,
                custom_chromium: None,
            },
        }
    }

    pub(super) fn from_directory(target_path: &'a Path, layout: &'a WindowsAppLayout) -> Self {
        let index = index_directory_layout(layout);
        Self {
            source: EvidenceSource::Directory {
                target_path,
                layout,
                index,
                exe_fuse: None,
                webview2_static: None,
                custom_chromium: None,
            },
        }
    }

    pub(super) fn is_macos(&self) -> bool {
        matches!(self.source, EvidenceSource::MacOs { .. })
    }

    pub(super) fn target_path(&self) -> PathBuf {
        match &self.source {
            EvidenceSource::MacOs { info, .. } => info.bundle_path.clone(),
            EvidenceSource::Directory { target_path, .. } => target_path.to_path_buf(),
        }
    }

    pub(super) fn platform_format(&self) -> &'static str {
        match &self.source {
            EvidenceSource::MacOs { .. } => "macos-app",
            EvidenceSource::Directory { target_path, .. } => {
                if target_path.is_file() {
                    "executable"
                } else {
                    "directory"
                }
            }
        }
    }

    pub(super) fn executable(&self) -> PathBuf {
        match &self.source {
            EvidenceSource::MacOs { info, .. } => info.executable.clone(),
            EvidenceSource::Directory { layout, .. } => layout.executable.clone(),
        }
    }

    pub(super) fn alternate_executables(&self) -> Vec<PathBuf> {
        match &self.source {
            EvidenceSource::MacOs { info, .. } => info.alternate_executables.clone(),
            EvidenceSource::Directory { layout, .. } => layout.alternate_executables.clone(),
        }
    }

    pub(super) fn macos_framework(
        &self,
        bundle_id: &str,
        dir_name: &str,
    ) -> Option<&'a FrameworkInfo> {
        let EvidenceSource::MacOs { info, .. } = &self.source else {
            return None;
        };
        info.framework_details
            .iter()
            .find(|f| f.bundle_id.as_deref() == Some(bundle_id) || f.dir_name == dir_name)
    }

    pub(super) fn macos_qtwebengine_component(&self) -> Option<String> {
        let EvidenceSource::MacOs { info, .. } = &self.source else {
            return None;
        };
        if let Some(fw) = info.framework_details.iter().find(|f| {
            let lower = f.dir_name.to_ascii_lowercase();
            (lower.starts_with("qt") && lower.contains("webenginecore"))
                || f.bundle_id
                    .as_deref()
                    .is_some_and(|id| id.to_ascii_lowercase().contains("qtwebenginecore"))
        }) {
            return Some(fw.dir_name.clone());
        }
        if let Some(lib) = info
            .linked_libraries
            .iter()
            .find(|l| l.to_ascii_lowercase().contains("webenginecore"))
        {
            return Some(
                Path::new(lib)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(lib.as_str())
                    .to_owned(),
            );
        }
        info.nested_components.iter().find_map(|p| {
            let name = p.file_name()?.to_str()?;
            let lower = name.to_ascii_lowercase();
            (lower.contains("qt") && lower.contains("webenginecore")).then(|| name.to_owned())
        })
    }

    pub(super) fn macos_cef_component(&self) -> Option<(String, bool)> {
        let EvidenceSource::MacOs { info, .. } = &self.source else {
            return None;
        };
        let has_jcef = info.nested_components.iter().any(|p| {
            let s = p.to_string_lossy().to_ascii_lowercase();
            s.contains("libjcef") || s.contains("jcef_helper") || s.contains("/jbr/")
        }) || info
            .linked_libraries
            .iter()
            .any(|l| l.to_ascii_lowercase().contains("jcef"));

        if let Some(fw) =
            self.macos_framework("org.cef.framework", "Chromium Embedded Framework.framework")
        {
            return Some((fw.dir_name.clone(), has_jcef));
        }
        if let Some(nested) = info.nested_components.iter().find(|p| {
            let lower = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            lower.starts_with("libcef") || lower.starts_with("libjcef") || lower == "jcef_helper"
        }) {
            let name = nested
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("libcef")
                .to_owned();
            let is_jcef = has_jcef || name.to_ascii_lowercase().contains("jcef");
            return Some((name, is_jcef));
        }
        None
    }

    pub(super) fn is_jcef(&self) -> bool {
        match &self.source {
            EvidenceSource::MacOs { .. } => self
                .macos_cef_component()
                .is_some_and(|(_, has_jcef)| has_jcef),
            EvidenceSource::Directory { index, .. } => index.has_cef && index.has_jcef,
        }
    }

    pub(super) fn macos_electron_markers(&mut self) -> (Option<bool>, ElectronFuseState) {
        let EvidenceSource::MacOs {
            info,
            overrides,
            electron_markers,
            ..
        } = &mut self.source
        else {
            return (None, ElectronFuseState::default());
        };
        if let Some(cached) = *electron_markers {
            return cached;
        }
        let scanned =
            if overrides.has_handle_scope.is_some() || overrides.has_electron_fuse.is_some() {
                (
                    overrides.has_handle_scope,
                    ElectronFuseState {
                        found: overrides.has_electron_fuse.unwrap_or(false),
                        ..ElectronFuseState::default()
                    },
                )
            } else if let Some(fw_exe) = info
                .framework_details
                .iter()
                .find(|f| {
                    f.bundle_id.as_deref() == Some("com.github.Electron.framework")
                        || f.dir_name == "Electron Framework.framework"
                })
                .and_then(|f| f.executable.as_deref())
            {
                let markers = scan_binary_markers(fw_exe, &[HANDLE_SCOPE_SYMBOL]);
                let fuse = scan_electron_fuses(fw_exe);
                (Some(markers[0]), fuse)
            } else {
                (None, ElectronFuseState::default())
            };
        *electron_markers = Some(scanned);
        scanned
    }

    pub(super) fn directory_electron_fuse(&mut self) -> ElectronFuseState {
        let EvidenceSource::Directory {
            layout, exe_fuse, ..
        } = &mut self.source
        else {
            return ElectronFuseState::default();
        };
        if let Some(cached) = *exe_fuse {
            return cached;
        }
        let state = scan_electron_fuses(&layout.executable);
        *exe_fuse = Some(state);
        state
    }

    pub(super) fn directory_webview2_static_loader(&mut self) -> bool {
        let EvidenceSource::Directory {
            layout,
            webview2_static,
            ..
        } = &mut self.source
        else {
            return false;
        };
        if let Some(cached) = *webview2_static {
            return cached;
        }
        let mut wv2_exes = vec![layout.executable.clone()];
        for candidate in &layout.component_files {
            if is_sibling_primary_exe(candidate, layout) {
                wv2_exes.push(candidate.clone());
            }
        }
        let found = wv2_exes.iter().any(|exe| {
            let markers = scan_binary_markers(
                exe,
                &[
                    WEBVIEW2_STATIC_MARKER_UTF16,
                    WEBVIEW2_STATIC_MARKER_ASCII,
                    WEBVIEW2_CREATE_ENV_ASCII,
                ],
            );
            // Match MSVC UTF-16LE static loader, or strict conjunction of narrow/UTF-8
            // WebView2 loader + environment API markers (as embedded by Go/Wails loaders).
            markers[0] || (markers[1] && markers[2])
        });
        *webview2_static = Some(found);
        found
    }

    pub(super) fn custom_chromium_component(&mut self) -> Option<String> {
        match &mut self.source {
            EvidenceSource::MacOs {
                info,
                overrides,
                custom_chromium,
                ..
            } => {
                if let Some(cached) = custom_chromium {
                    return cached.clone();
                }
                let result = if let Some(overridden) = &overrides.custom_chromium_component {
                    overridden.clone()
                } else {
                    let mut hit = None;
                    for fw in &info.framework_details {
                        if let Some(exe) = fw.executable.as_deref() {
                            let markers = scan_binary_markers(
                                exe,
                                &[CHROMIUM_SWITCH_MARKER, CHROMIUM_PORT_FILE_MARKER],
                            );
                            if markers[0] && markers[1] {
                                hit = Some(fw.dir_name.clone());
                                break;
                            }
                        }
                    }
                    if hit.is_none() {
                        let markers = scan_binary_markers(
                            &info.executable,
                            &[CHROMIUM_SWITCH_MARKER, CHROMIUM_PORT_FILE_MARKER],
                        );
                        if markers[0] && markers[1] {
                            hit = info
                                .executable
                                .file_name()
                                .and_then(|s| s.to_str())
                                .map(str::to_owned);
                        }
                    }
                    hit
                };
                *custom_chromium = Some(result.clone());
                result
            }
            EvidenceSource::Directory {
                layout,
                custom_chromium,
                ..
            } => {
                if let Some(cached) = custom_chromium {
                    return cached.clone();
                }
                let mut scan_targets = vec![layout.executable.clone()];
                scan_targets.extend(crate::companions::component_candidates(layout));
                let mut hit = None;
                for candidate in scan_targets {
                    let markers = scan_binary_markers(
                        &candidate,
                        &[
                            CHROMIUM_SWITCH_MARKER,
                            CHROMIUM_PORT_FILE_MARKER,
                            CHROMIUM_PORT_FILE_MARKER_UTF16,
                        ],
                    );
                    if markers[0] && (markers[1] || markers[2]) {
                        hit = Some(
                            candidate
                                .file_name()
                                .and_then(|s| s.to_str())
                                .unwrap_or_default()
                                .to_owned(),
                        );
                        break;
                    }
                }
                *custom_chromium = Some(hit.clone());
                hit
            }
        }
    }
}

pub(crate) fn is_sibling_primary_exe(path: &Path, layout: &WindowsAppLayout) -> bool {
    path != layout.executable
        && path.parent() == Some(layout.component_dir.as_path())
        && path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
        && !injectra_platform_windows::is_auxiliary_exe_path(path)
}

fn is_qtwebengine_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == "qt6webenginecore.dll"
        || lower == "qt5webenginecore.dll"
        || lower.starts_with("libqt6webenginecore.so")
        || lower.starts_with("libqt5webenginecore.so")
        || lower.starts_with("libqt6webenginecore")
        || lower.starts_with("libqt5webenginecore")
}

fn index_directory_layout(layout: &WindowsAppLayout) -> DirectoryIndex {
    let mut base_detected = Vec::new();
    if let Some(arch) = layout.pe_arch {
        base_detected.push(format!("pe-{}", arch.as_str()));
    }
    if !layout.asar_integrity.is_empty() {
        base_detected.push("pe-asar-integrity".into());
    }

    let mut has_nw = false;
    let mut has_cef = false;
    let mut has_jcef = false;
    let mut has_qtwebengine = false;
    let mut has_gecko = false;
    let mut has_webview2_dll = false;
    let electron_resources = layout.resources_dirs.first().cloned();

    for file in &layout.component_files {
        let name = file
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let path_lower = file.to_string_lossy().to_ascii_lowercase();
        if name.eq_ignore_ascii_case("nw.dll") || name == "libnw.so" {
            has_nw = true;
            push_unique(&mut base_detected, name);
        } else if name.eq_ignore_ascii_case("libcef.dll") || name == "libcef.so" {
            has_cef = true;
            if path_lower.contains("/jbr/") || path_lower.contains("\\jbr\\") {
                has_jcef = true;
            }
            push_unique(&mut base_detected, name);
        } else if name.eq_ignore_ascii_case("jcef.dll")
            || name == "libjcef.so"
            || name.eq_ignore_ascii_case("jcef_helper.exe")
        {
            has_cef = true;
            has_jcef = true;
            push_unique(&mut base_detected, name);
        } else if is_qtwebengine_name(name) {
            has_qtwebengine = true;
            push_unique(&mut base_detected, name);
        } else if name.eq_ignore_ascii_case("xul.dll") || name == "libxul.so" {
            has_gecko = true;
            push_unique(&mut base_detected, name);
        } else if name.eq_ignore_ascii_case("WebView2Loader.dll") {
            has_webview2_dll = true;
            push_unique(&mut base_detected, name);
        } else if name == "app.asar" {
            push_unique(&mut base_detected, "app.asar");
        } else if name == "package.json"
            && file
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                == Some("app")
        {
            push_unique(&mut base_detected, "app/package.json");
        }
    }

    // Supplement file-based layout signals with PE Import / Delay-Import tables.
    for imported in &layout.imported_dlls {
        if is_qtwebengine_name(imported) {
            has_qtwebengine = true;
            push_unique(&mut base_detected, &format!("pe-import:{imported}"));
        } else if imported.eq_ignore_ascii_case("WebView2Loader.dll") {
            has_webview2_dll = true;
            push_unique(&mut base_detected, &format!("pe-import:{imported}"));
        } else if imported.eq_ignore_ascii_case("libcef.dll") {
            has_cef = true;
            push_unique(&mut base_detected, &format!("pe-import:{imported}"));
        } else if imported.eq_ignore_ascii_case("jcef.dll") {
            has_cef = true;
            has_jcef = true;
            push_unique(&mut base_detected, &format!("pe-import:{imported}"));
        } else if imported.eq_ignore_ascii_case("nw.dll") {
            has_nw = true;
            push_unique(&mut base_detected, &format!("pe-import:{imported}"));
        } else if imported.eq_ignore_ascii_case("xul.dll") {
            has_gecko = true;
            push_unique(&mut base_detected, &format!("pe-import:{imported}"));
        }
    }

    DirectoryIndex {
        base_detected,
        has_nw,
        has_cef,
        has_jcef,
        has_qtwebengine,
        has_gecko,
        has_webview2_dll,
        electron_resources,
    }
}

fn push_unique(list: &mut Vec<String>, item: &str) {
    if !list.iter().any(|existing| existing == item) {
        list.push(item.to_owned());
    }
}
