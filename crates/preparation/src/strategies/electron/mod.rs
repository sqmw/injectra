//! Pure-Rust Electron preparation strategy (CJS & ESM across directory, ASAR, and nested ASAR).
pub(crate) mod integrity_macos;

use crate::{
    DataMode, LaunchSpec, PreparationPlan, Probe, ProbeOutcome,
    artifact::CONTROL_PLANE_BOOTSTRAP_V1,
    asar, invalid,
    packaging::{
        macos::{
            MACOS_PACKAGING_ID, MACOS_SIGNING_POLICY, MacOsDescription, copy_sealed_bundle,
            describe_bundle, finalize_bundle,
        },
        windows::{
            WINDOWS_PACKAGING_ID, WINDOWS_SIGNING_POLICY, copy_windows_tree,
            find_pe_integrity_binaries, find_windows_packages, select_windows_exe,
            select_windows_package, update_pe_integrity_binaries,
        },
    },
    rpc::{NodeTool, ensure_supported_host, run_node_op},
    workspace::{ensure_writable, file_sha, sha},
};
use injectra_asar::is_safe_relative;
use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_common::normalize_canonical_path as canonical_path;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use integrity_macos::{
    ElectronFrameworkRef, MacOsAsarIntegrityEntry, binary_has_fuse_v2_sentinel,
    locate_electron_framework, patch_derived_framework_integrity, read_asar_integrity_plist,
};

#[derive(Debug, Deserialize)]
struct EntryInspectResult {
    strategy: String,
    main: String,
    #[serde(default)]
    archive: Option<PathBuf>,
    #[serde(default)]
    insert_byte_offset: Option<usize>,
    #[serde(default)]
    delegate_source: Option<String>,
}

pub(crate) enum PlatformProbeContext {
    MacOs {
        description: MacOsDescription,
        framework: ElectronFrameworkRef,
        original_integrity: BTreeMap<String, MacOsAsarIntegrityEntry>,
    },
    Windows {
        rel_exe: String,
        pe_integrity_rels: Vec<String>,
    },
}

pub(crate) struct ElectronProbe {
    pub(crate) public: Probe,
    pub(crate) package_json: Value,
    pub(crate) package_hash: String,
    pub(crate) entry_bytes: Vec<u8>,
    pub(crate) entry_archive: Option<PathBuf>,
    pub(crate) insert_byte_offset: Option<usize>,
    pub(crate) delegate_source: Option<String>,
    pub(crate) platform: PlatformProbeContext,
}

impl ElectronProbe {
    pub(crate) fn packaging_id(&self) -> &'static str {
        match self.platform {
            PlatformProbeContext::MacOs { .. } => MACOS_PACKAGING_ID,
            PlatformProbeContext::Windows { .. } => WINDOWS_PACKAGING_ID,
        }
    }

    pub(crate) fn signing_policy(&self) -> &'static str {
        match self.platform {
            PlatformProbeContext::MacOs { .. } => MACOS_SIGNING_POLICY,
            PlatformProbeContext::Windows { .. } => WINDOWS_SIGNING_POLICY,
        }
    }

    pub(crate) fn app_dirname(&self) -> &'static str {
        match self.platform {
            PlatformProbeContext::MacOs { .. } => "Prepared.app",
            PlatformProbeContext::Windows { .. } => "PreparedApp",
        }
    }

    pub(crate) fn rel_executable(&self) -> PathBuf {
        match &self.platform {
            PlatformProbeContext::MacOs { description, .. } => {
                PathBuf::from("Contents/MacOS").join(&description.info.executable)
            }
            PlatformProbeContext::Windows { rel_exe, .. } => PathBuf::from(rel_exe),
        }
    }

    pub(crate) fn launch_spec(&self, executable: PathBuf) -> LaunchSpec {
        let isolated_args = match self.platform {
            PlatformProbeContext::MacOs { .. } => vec![
                "--user-data-dir={profile}".into(),
                "--use-mock-keychain".into(),
            ],
            PlatformProbeContext::Windows { .. } => vec![
                "--user-data-dir={profile}".into(),
                "--no-first-run".into(),
                "--no-default-browser-check".into(),
            ],
        };
        LaunchSpec {
            executable,
            isolated_args,
            extra_args: Vec::new(),
            env: BTreeMap::new(),
        }
    }

    pub(crate) fn validate_data_mode(&self, data_mode: DataMode) -> Result<()> {
        if data_mode == DataMode::Isolated && self.public.sandboxed {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "Unsupported: sandbox container isolation requires a supported target profile; select explicitly approved shared data",
            ));
        }
        Ok(())
    }

    pub(crate) fn plan_payload(&self, data_mode: DataMode) -> PreparationPlan {
        let is_delegate = self.public.entry_strategy == "main-delegate"
            || self.public.entry_strategy == "esm-delegate";
        let reason = match self.public.entry_strategy.as_str() {
            "esm-delegate" => {
                "Delegate original ESM main through .injectra/entry.mjs; preserve original entry bytes"
            }
            "main-delegate" => {
                "Delegate original main through host loader; preserve original entry bytes"
            }
            _ => "Load bootstrap after directives, preserving original CJS module identity",
        };
        let target_file = if is_delegate {
            "package.json"
        } else {
            self.public.main_entry.as_str()
        };
        let before = if is_delegate {
            Some(self.package_hash.clone())
        } else {
            self.public
                .baseline
                .get(&format!("entry:{}", self.public.main_entry))
                .cloned()
        };
        PreparationPlan {
            probe: self.public.clone(),
            data_mode,
            changes: vec![
                json!({
                    "path": format!("{}/{}", self.public.package_root, target_file),
                    "origin": "injectra",
                    "reason": reason,
                    "before": before,
                    "after": Value::Null,
                }),
                json!({
                    "path": format!("{}/.injectra", self.public.package_root),
                    "origin": "injectra",
                    "reason": "Owned generic bootstrap and configuration",
                    "before": Value::Null,
                    "after": Value::Null,
                }),
            ],
            signing_policy: self.signing_policy().to_owned(),
        }
    }
}

fn validate_archive_tree(node: &Value, prefix: &str) -> Result<()> {
    let Some(files) = node.get("files").and_then(Value::as_object) else {
        return Ok(());
    };
    for (name, child) in files {
        let rel = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if !is_safe_relative(&rel) {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "Unsupported: unsafe archive path",
            ));
        }
        if let Some(link) = child.get("link").and_then(Value::as_str)
            && !is_safe_relative(link)
        {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "Unsupported: unsafe archive symlink",
            ));
        }
        validate_archive_tree(child, &rel)?;
    }
    Ok(())
}

fn validate_no_reserved_namespace(base: &Path, layout: &str) -> Result<()> {
    if layout == "asar" {
        let raw = asar::read_header(base)?;
        let header: Value = serde_json::from_str(&raw.header_json)
            .map_err(|e| invalid(format!("Invalid ASAR header JSON: {e}")))?;
        validate_archive_tree(&header, "")?;
        if header
            .get("files")
            .and_then(|f| f.get(".injectra"))
            .is_some()
        {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "Unsupported: package already contains reserved .injectra namespace",
            ));
        }
    } else if base.join(".injectra").exists() {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Unsupported: package already contains reserved .injectra namespace",
        ));
    }
    Ok(())
}

fn read_package_file(base: &Path, layout: &str, rel_file: &str) -> Result<Vec<u8>> {
    if !is_safe_relative(rel_file) {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Unsupported: unsafe package entry",
        ));
    }
    if layout == "asar" {
        return asar::extract_file(base, rel_file);
    }
    let canonical_base = fs::canonicalize(base)?;
    let target = fs::canonicalize(base.join(rel_file))?;
    if !target.starts_with(&canonical_base) {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Unsupported: entry resolves outside package",
        ));
    }
    Ok(fs::read(target)?)
}

fn read_entry_bytes(base: &Path, layout: &str, entry: &EntryInspectResult) -> Result<Vec<u8>> {
    if let Some(archive) = &entry.archive {
        let rel_archive = archive
            .strip_prefix(fs::canonicalize(base)?)
            .map_err(|_| invalid("Nested archive escapes package"))?;
        let prefix = rel_archive.to_string_lossy().replace('\\', "/");
        let inside = entry
            .main
            .strip_prefix(&format!("{prefix}/"))
            .ok_or_else(|| invalid("Nested entry does not match nested archive"))?;
        return asar::extract_file(archive, inside);
    }
    read_package_file(base, layout, &entry.main)
}

fn rel_posix_string(root: &Path, path: &Path) -> Result<String> {
    let rel = path.strip_prefix(root).map_err(|_| {
        Error::prepare(
            ErrorKind::Unsupported,
            "Unsupported: path escapes target root",
        )
    })?;
    let mut parts = Vec::new();
    for c in rel.components() {
        parts.push(c.as_os_str().to_string_lossy().into_owned());
    }
    Ok(parts.join("/"))
}

fn posix_relative_require(from_file: &str, to_file: &str) -> String {
    let from_dir: Vec<&str> = from_file
        .rsplit_once('/')
        .map(|(dir, _)| dir.split('/').filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    let to_parts: Vec<&str> = to_file.split('/').filter(|s| !s.is_empty()).collect();
    let common = from_dir
        .iter()
        .zip(to_parts.iter())
        .take_while(|(a, b)| a == b)
        .count();
    let mut rel = vec![".."; from_dir.len() - common];
    rel.extend_from_slice(&to_parts[common..]);
    let joined = rel.join("/");
    if joined.starts_with("./") || joined.starts_with("../") {
        joined
    } else {
        format!("./{joined}")
    }
}

pub(crate) fn probe(source_input: &Path) -> Result<ProbeOutcome<ElectronProbe>> {
    ensure_supported_host()?;
    let result = if cfg!(target_os = "macos") {
        probe_macos(source_input)
    } else if cfg!(windows) {
        probe_windows(source_input)
    } else {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Preparation supports macOS Apple Silicon and Windows x64/x86 only",
        ));
    };
    match result {
        Ok(Some(p)) => Ok(ProbeOutcome::Matched(p)),
        Ok(None) => Ok(ProbeOutcome::NotApplicable),
        Err(err) if err.kind == ErrorKind::Unsupported => Ok(ProbeOutcome::Unsupported {
            reason: err.to_string(),
        }),
        Err(err) => Err(err),
    }
}

fn probe_macos(source_input: &Path) -> Result<Option<ElectronProbe>> {
    let app = canonical_path(source_input)?;
    let Some(framework) = locate_electron_framework(&app)? else {
        return Ok(None);
    };
    let description = describe_bundle(&app)?;
    let resources = app.join("Contents/Resources");
    let has_asar = resources.join("app.asar").is_file();
    let has_dir = resources.join("app/package.json").is_file();
    if has_asar == has_dir {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Unsupported: expected exactly one app.asar or directory package",
        ));
    }
    let layout = if has_asar { "asar" } else { "directory" };
    let package_root = if has_asar {
        "Contents/Resources/app.asar".to_owned()
    } else {
        "Contents/Resources/app".to_owned()
    };
    let base = app.join(&package_root);
    validate_no_reserved_namespace(&base, layout)?;
    let package_bytes = read_package_file(&base, layout, "package.json")?;
    let package_text = std::str::from_utf8(&package_bytes)
        .map_err(|_| invalid("package.json is not valid UTF-8"))?
        .trim_start_matches('\u{feff}');
    let package_json: Value = serde_json::from_str(package_text)
        .map_err(|e| invalid(format!("Invalid package.json: {e}")))?;
    let package_hash = sha(&package_bytes);

    let entry: EntryInspectResult = run_node_op(
        NodeTool::Acorn,
        json!({
            "operation": "inspect-entry",
            "base": base,
            "layout": layout,
            "pkg": package_json,
        }),
    )?;
    let entry_bytes = read_entry_bytes(&base, layout, &entry)?;

    let exe_rel = format!("Contents/MacOS/{}", description.info.executable);
    let pkg_baseline_key = if layout == "asar" {
        package_root.clone()
    } else {
        format!("{package_root}/package.json")
    };
    let mut baseline = BTreeMap::new();
    for rel in [
        "Contents/Info.plist".to_owned(),
        exe_rel.clone(),
        "Contents/_CodeSignature/CodeResources".to_owned(),
        pkg_baseline_key,
    ] {
        baseline.insert(rel.clone(), file_sha(&app.join(&rel))?);
    }
    baseline.insert(format!("entry:{}", entry.main), sha(&entry_bytes));
    if let Some(archive) = &entry.archive {
        baseline.insert(rel_posix_string(&app, archive)?, file_sha(archive)?);
    }

    let fw_exe = app.join(&framework.executable_rel);
    if !fw_exe.is_file() {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Unsupported: Electron Framework was not found",
        ));
    }
    let integrity_digest = binary_has_fuse_v2_sentinel(&fw_exe)?;
    let original_integrity = read_asar_integrity_plist(&app.join("Contents/Info.plist"))?;
    let executable = app.join(&exe_rel);

    Ok(Some(ElectronProbe {
        public: Probe {
            source_app: app,
            executable,
            bundle_id: description.info.bundle_id.clone(),
            version: description.info.version.clone(),
            layout: layout.to_owned(),
            package_root,
            main_entry: entry.main,
            sandboxed: description.sandboxed,
            baseline,
            integrity_digest,
            entry_strategy: entry.strategy,
        },
        package_json,
        package_hash,
        entry_bytes,
        entry_archive: entry.archive,
        insert_byte_offset: entry.insert_byte_offset,
        delegate_source: entry.delegate_source,
        platform: PlatformProbeContext::MacOs {
            description,
            framework,
            original_integrity,
        },
    }))
}

fn probe_windows(source_input: &Path) -> Result<Option<ElectronProbe>> {
    let resolved = canonical_path(source_input)?;
    let (source_root, explicit_exe) = if resolved.is_file() {
        let parent = resolved
            .parent()
            .ok_or_else(|| invalid("Executable has no parent directory"))?
            .to_path_buf();
        (parent, Some(resolved))
    } else {
        (resolved, None)
    };
    let packages = find_windows_packages(&source_root)?;
    if packages.is_empty() {
        return Ok(None);
    }
    let picked = select_windows_package(packages)?;
    let layout = picked.layout;
    let base = picked.base;
    let package_root = picked.package_root;
    validate_no_reserved_namespace(&base, layout)?;

    let component_dir = base
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| invalid("Package has no component directory"))?
        .to_path_buf();
    let executable = select_windows_exe(&source_root, &component_dir, explicit_exe.as_deref())?;
    let rel_exe = rel_posix_string(&source_root, &executable)?;
    if rel_exe.is_empty() || rel_exe.starts_with("..") {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Unsupported: executable outside target root",
        ));
    }

    let package_bytes = read_package_file(&base, layout, "package.json")?;
    let package_text = std::str::from_utf8(&package_bytes)
        .map_err(|_| invalid("package.json is not valid UTF-8"))?
        .trim_start_matches('\u{feff}');
    let package_json: Value = serde_json::from_str(package_text)
        .map_err(|e| invalid(format!("Invalid package.json: {e}")))?;
    let package_hash = sha(&package_bytes);

    let entry: EntryInspectResult = run_node_op(
        NodeTool::Acorn,
        json!({
            "operation": "inspect-entry",
            "base": base,
            "layout": layout,
            "pkg": package_json,
        }),
    )?;
    let entry_bytes = read_entry_bytes(&base, layout, &entry)?;

    let mut baseline = BTreeMap::new();
    baseline.insert(rel_exe.clone(), file_sha(&executable)?);
    let pkg_baseline_key = if layout == "asar" {
        package_root.clone()
    } else {
        format!("{package_root}/package.json")
    };
    let pkg_baseline_file = if layout == "asar" {
        base.clone()
    } else {
        base.join("package.json")
    };
    baseline.insert(pkg_baseline_key, file_sha(&pkg_baseline_file)?);
    baseline.insert(format!("entry:{}", entry.main), sha(&entry_bytes));
    if let Some(archive) = &entry.archive {
        baseline.insert(rel_posix_string(&source_root, archive)?, file_sha(archive)?);
    }

    let pe_targets = find_pe_integrity_binaries(&executable, &component_dir);
    let mut pe_integrity_rels = Vec::with_capacity(pe_targets.len());
    for target in &pe_targets {
        if let Ok(rel) = rel_posix_string(&source_root, target) {
            pe_integrity_rels.push(rel);
        }
    }
    let bundle_id = package_json
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let version = package_json
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_owned();

    Ok(Some(ElectronProbe {
        public: Probe {
            source_app: source_root,
            executable,
            bundle_id,
            version,
            layout: layout.to_owned(),
            package_root,
            main_entry: entry.main,
            sandboxed: false,
            baseline,
            integrity_digest: !pe_integrity_rels.is_empty(),
            entry_strategy: entry.strategy,
        },
        package_json,
        package_hash,
        entry_bytes,
        entry_archive: entry.archive,
        insert_byte_offset: entry.insert_byte_offset,
        delegate_source: entry.delegate_source,
        platform: PlatformProbeContext::Windows {
            rel_exe,
            pe_integrity_rels,
        },
    }))
}

pub(crate) fn build_replacements(
    probe: &ElectronProbe,
    config: &Value,
) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut map = BTreeMap::new();
    map.insert(
        ".injectra/bootstrap.cjs".into(),
        injectra_bootstrap::BOOTSTRAP_SOURCE.as_bytes().to_vec(),
    );
    map.insert(
        ".injectra/evaluation.cjs".into(),
        injectra_bootstrap::EVALUATION_SOURCE.as_bytes().to_vec(),
    );
    map.insert(
        ".injectra/config.json".into(),
        serde_json::to_vec(config).map_err(|e| invalid(e.to_string()))?,
    );

    match probe.public.entry_strategy.as_str() {
        "main-delegate" => {
            let mut pkg = probe.package_json.clone();
            pkg["main"] = Value::String("./.injectra/entry.cjs".into());
            let mut bytes = serde_json::to_vec_pretty(&pkg).map_err(|e| invalid(e.to_string()))?;
            bytes.push(b'\n');
            map.insert("package.json".into(), bytes);
            let src = probe
                .delegate_source
                .as_deref()
                .ok_or_else(|| invalid("Missing main-delegate source"))?;
            map.insert(".injectra/entry.cjs".into(), src.as_bytes().to_vec());
        }
        "esm-delegate" => {
            let mut pkg = probe.package_json.clone();
            pkg["main"] = Value::String("./.injectra/entry.mjs".into());
            let mut bytes = serde_json::to_vec_pretty(&pkg).map_err(|e| invalid(e.to_string()))?;
            bytes.push(b'\n');
            map.insert("package.json".into(), bytes);
            let src = probe
                .delegate_source
                .as_deref()
                .ok_or_else(|| invalid("Missing esm-delegate source"))?;
            map.insert(".injectra/entry.mjs".into(), src.as_bytes().to_vec());
        }
        "cjs-insert" => {
            let offset = probe
                .insert_byte_offset
                .ok_or_else(|| invalid("Missing CJS insert offset"))?;
            if offset > probe.entry_bytes.len() {
                return Err(invalid("CJS insert offset exceeds entry length"));
            }
            let req_path =
                posix_relative_require(&probe.public.main_entry, ".injectra/bootstrap.cjs");
            let req_lit = serde_json::to_string(&req_path).map_err(|e| invalid(e.to_string()))?;
            let addition = format!("\n;module.require({req_lit});\n");
            let mut patched = Vec::with_capacity(probe.entry_bytes.len() + addition.len());
            patched.extend_from_slice(&probe.entry_bytes[..offset]);
            patched.extend_from_slice(addition.as_bytes());
            patched.extend_from_slice(&probe.entry_bytes[offset..]);
            map.insert(probe.public.main_entry.clone(), patched);
        }
        other => {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                format!("Unsupported entry strategy: {other}"),
            ));
        }
    }
    Ok(map)
}

pub(crate) fn stage_copy(probe: &ElectronProbe, dest: &Path) -> Result<Vec<String>> {
    match &probe.platform {
        PlatformProbeContext::MacOs { description, .. } => {
            copy_sealed_bundle(&probe.public.source_app, dest, description)
        }
        PlatformProbeContext::Windows { .. } => {
            copy_windows_tree(&probe.public.source_app, dest, &probe.public.package_root)
        }
    }
}

pub(crate) fn apply_patches(
    probe: &ElectronProbe,
    root: &Path,
    dest: &Path,
    replacements: &BTreeMap<String, Vec<u8>>,
) -> Result<(Option<String>, Option<String>, Vec<Value>)> {
    let mut changes = Vec::with_capacity(replacements.len());
    for (rel, bytes) in replacements {
        let before = if rel == "package.json" {
            Some(probe.package_hash.clone())
        } else if rel == &probe.public.main_entry {
            probe
                .public
                .baseline
                .get(&format!("entry:{}", probe.public.main_entry))
                .cloned()
        } else {
            None
        };
        changes.push(json!({
            "path": format!("{}/{rel}", probe.public.package_root),
            "origin": "injectra",
            "reason": if rel == &probe.public.main_entry {
                "Bootstrap insertion after CJS directives"
            } else {
                "Owned preparation resource"
            },
            "before": before,
            "after": sha(bytes),
        }));
    }

    if probe.public.layout == "asar" {
        let archive_path = dest.join(&probe.public.package_root);
        let old_hash = sha(asar::read_header(&archive_path)?.header_json.as_bytes());
        let rebuilt = root.join("rebuilt.asar");
        let next_hash = if matches!(probe.platform, PlatformProbeContext::MacOs { .. }) {
            asar::rebuild(&archive_path, &rebuilt, replacements)?
        } else {
            asar::append_rewrite(&archive_path, &rebuilt, replacements)?
        };
        ensure_writable(&archive_path)?;
        fs::copy(&rebuilt, &archive_path)?;
        let rebuilt_unpacked = asar::unpacked_dir(&rebuilt);
        if rebuilt_unpacked.is_dir() {
            let dest_unpacked = asar::unpacked_dir(&archive_path);
            if dest_unpacked.exists() {
                fs::remove_dir_all(&dest_unpacked)?;
            }
            fs::rename(&rebuilt_unpacked, &dest_unpacked)?;
        }
        let _ = fs::remove_file(&rebuilt);
        return Ok((Some(old_hash), Some(next_hash), changes));
    }

    for (rel, bytes) in replacements {
        let out = dest.join(&probe.public.package_root).join(rel);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        ensure_writable(&out)?;
        fs::write(&out, bytes)?;
    }

    if let Some(archive) = &probe.entry_archive {
        let rel_arch = rel_posix_string(&probe.public.source_app, archive)?;
        let expected = probe
            .public
            .baseline
            .get(&rel_arch)
            .ok_or_else(|| invalid("Missing nested archive baseline"))?;
        if file_sha(&dest.join(&rel_arch))? != *expected {
            return Err(invalid("Original nested archive changed"));
        }
    }
    Ok((None, None, changes))
}

pub(crate) fn finalize(
    probe: &ElectronProbe,
    dest: &Path,
    asar_old_hash: Option<&str>,
    asar_hash: Option<&str>,
) -> Result<Vec<Value>> {
    match &probe.platform {
        PlatformProbeContext::MacOs {
            description,
            framework,
            original_integrity,
        } => {
            let mut next_integrity = original_integrity.clone();
            if let Some(hash) = asar_hash {
                next_integrity.insert(
                    "Resources/app.asar".into(),
                    MacOsAsarIntegrityEntry {
                        algorithm: "SHA256".into(),
                        hash: hash.to_owned(),
                    },
                );
            }
            let mut plist_updates = BTreeMap::new();
            if asar_hash.is_some() {
                plist_updates.insert(
                    "ElectronAsarIntegrity".into(),
                    serde_json::to_value(&next_integrity).map_err(|e| invalid(e.to_string()))?,
                );
            }
            let mut extra_sign_paths = Vec::new();
            if let Some(patch) = patch_derived_framework_integrity(
                dest,
                framework,
                probe.public.integrity_digest,
                original_integrity,
                &next_integrity,
            )? && patch.slots_patched > 0
            {
                extra_sign_paths.push(patch.framework_bundle_rel);
            }
            let finalized = finalize_bundle(dest, &plist_updates, true, &extra_sign_paths)?;
            if !finalized.signature_valid {
                return Err(invalid("Derived macOS signature validation failed"));
            }
            let mut extra_changes = Vec::new();
            for signed_path in finalized.signed_nested {
                extra_changes.push(json!({
                    "path": signed_path,
                    "origin": "injectra",
                    "reason": "Local test signing of nested native code",
                    "before": Value::Null,
                    "after": Value::Null,
                }));
            }
            let exe_rel = format!("Contents/MacOS/{}", description.info.executable);
            extra_changes.push(json!({
                "path": exe_rel,
                "origin": "injectra",
                "reason": "Local test signing of app executable",
                "before": probe.public.baseline.get(&exe_rel),
                "after": file_sha(&dest.join(&exe_rel))?,
            }));
            extra_changes.push(json!({
                "path": "Contents/Info.plist",
                "origin": "injectra",
                "reason": "Derived identity and integrity metadata",
                "before": probe.public.baseline.get("Contents/Info.plist"),
                "after": file_sha(&dest.join("Contents/Info.plist"))?,
            }));
            extra_changes.push(json!({
                "path": "Contents/_CodeSignature",
                "origin": "injectra",
                "reason": "Local signing of outer and nested code; does not preserve vendor identity",
                "before": Value::Null,
                "after": Value::Null,
            }));
            Ok(extra_changes)
        }
        PlatformProbeContext::Windows {
            pe_integrity_rels, ..
        } => {
            let mut extra_changes = Vec::new();
            if probe.public.layout == "asar"
                && !pe_integrity_rels.is_empty()
                && let (Some(before), Some(after)) = (asar_old_hash, asar_hash)
            {
                let archive = dest.join(&probe.public.package_root);
                let binaries: Vec<PathBuf> =
                    pe_integrity_rels.iter().map(|rel| dest.join(rel)).collect();
                let updated =
                    update_pe_integrity_binaries(dest, &archive, &binaries, before, after)?;
                for rec in updated {
                    if rec.updates == 0 {
                        continue;
                    }
                    let rel = rel_posix_string(dest, &rec.binary)?;
                    extra_changes.push(json!({
                        "path": rel,
                        "origin": "injectra",
                        "reason": "Updated Windows PE INTEGRITY/ELECTRONASAR header digest",
                        "before": probe.public.baseline.get(&rel),
                        "after": file_sha(&rec.binary)?,
                    }));
                }
            }
            Ok(extra_changes)
        }
    }
}

/// Fast pure-Rust source baseline check without re-spawning Python/Node or re-reading frameworks.
pub(crate) fn verify_source_baseline_unchanged(probe: &ElectronProbe) -> Result<()> {
    for (key, expected_hash) in &probe.public.baseline {
        if let Some(entry_rel) = key.strip_prefix("entry:") {
            let current = if let Some(archive) = &probe.entry_archive {
                let base = probe.public.source_app.join(&probe.public.package_root);
                let rel_archive = archive
                    .strip_prefix(fs::canonicalize(&base)?)
                    .map_err(|_| invalid("Nested archive escapes package"))?;
                let prefix = rel_archive.to_string_lossy().replace('\\', "/");
                let inside = entry_rel
                    .strip_prefix(&format!("{prefix}/"))
                    .ok_or_else(|| invalid("Nested entry mismatch"))?;
                asar::extract_file(archive, inside)?
            } else {
                let base = probe.public.source_app.join(&probe.public.package_root);
                read_package_file(&base, &probe.public.layout, entry_rel)?
            };
            if sha(&current) != *expected_hash {
                return Err(invalid("Source application changed during preparation"));
            }
        } else {
            let current = file_sha(&probe.public.source_app.join(key))?;
            if current != *expected_hash {
                return Err(invalid("Source application changed during preparation"));
            }
        }
    }
    Ok(())
}

pub(crate) const fn control_plane() -> &'static str {
    CONTROL_PLANE_BOOTSTRAP_V1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_posix_relative_bootstrap_require_paths() {
        assert_eq!(
            posix_relative_require("main.js", ".injectra/bootstrap.cjs"),
            "./.injectra/bootstrap.cjs"
        );
        assert_eq!(
            posix_relative_require("dist/main/index.js", ".injectra/bootstrap.cjs"),
            "../../.injectra/bootstrap.cjs"
        );
        assert_eq!(
            posix_relative_require(".vite/build/index.js", ".injectra/bootstrap.cjs"),
            "../../.injectra/bootstrap.cjs"
        );
    }
}
