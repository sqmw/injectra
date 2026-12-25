use crate::{
    PreparationPlan, PrepareRequest, PreparedArtifact,
    artifact::{OWNERSHIP_TAG, OwnershipRecord, PairingRecord},
    asar, invalid, launch, private_dir, private_write,
    rpc::{self, FinishResponse, StageResponse},
    sha,
};
use injectra_core::Result;
use injectra_platform_common::{normalize_canonical_path as canonical_path, path_starts_with};
use serde_json::json;
use std::{collections::BTreeMap, fs};
use uuid::Uuid;

pub fn plan(request: &PrepareRequest) -> Result<PreparationPlan> {
    rpc::run(json!({
        "operation": "plan",
        "source_app": request.source_app,
        "data_mode": request.data_mode,
    }))
}

pub fn prepare(request: &PrepareRequest) -> Result<PreparedArtifact> {
    let plan = plan(request)?;
    let source = canonical_path(&plan.probe.source_app)?;
    if path_starts_with(&request.output_root, &source) {
        return Err(invalid("Output is inside source application"));
    }
    private_dir(&request.output_root)?;
    let output = canonical_path(&request.output_root)?;
    if path_starts_with(&output, &source) {
        return Err(invalid("Output is inside source application"));
    }
    let id = Uuid::new_v4().to_string();
    let root = output.join(&id);
    private_dir(&root)?;
    let platform = std::env::consts::OS.to_owned();
    let (app, executable) = if cfg!(target_os = "macos") {
        let app = root.join("Prepared.app");
        let executable = app.join("Contents/MacOS").join(
            plan.probe
                .executable
                .file_name()
                .ok_or("Missing executable")?,
        );
        (app, executable)
    } else {
        let app = root.join("PreparedApp");
        let probed_exe = canonical_path(&plan.probe.executable)?;
        let rel_exe = probed_exe
            .strip_prefix(&source)
            .map_err(|_| invalid("Resolved executable is outside source root"))?;
        let executable = app.join(rel_exe);
        (app, executable)
    };
    // Select once, persist in signed/owned config; dev must report conflicts rather than switch ports.
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let origin = format!("http://{}/", listener.local_addr()?);
    let key = injectra_bootstrap::random_token();
    let ownership = OwnershipRecord {
        owner: OWNERSHIP_TAG.into(),
        platform: platform.clone(),
        entry_strategy: None,
        attached_pid: None,
        id: id.clone(),
        app: app.clone(),
        source_app: source.clone(),
        data_mode: request.data_mode,
        controller_origin: origin.clone(),
        executable: executable.clone(),
    };
    private_write(
        &root.join("ownership.json"),
        &serde_json::to_vec(&ownership).unwrap(),
    )?;
    let pairing = PairingRecord {
        artifact: id.clone(),
        key: key.clone(),
    };
    private_write(
        &root.join("pairing.json"),
        &serde_json::to_vec(&pairing).unwrap(),
    )?;
    let config = json!({
        "version": 1,
        "artifact": id,
        "key": key,
        "controller_origin": origin,
    });
    let staged: StageResponse = rpc::run(json!({
        "operation": "prepare-stage",
        "source_app": source,
        "app": app,
        "data_mode": request.data_mode,
        "config": config,
    }))?;
    let (asar_old_hash, asar_hash) = if plan.probe.layout == "asar" {
        let mut replacements = BTreeMap::new();
        for item in &staged.replacements {
            let staged_path = item
                .staged_path
                .as_deref()
                .ok_or_else(|| invalid("Missing staged replacement file path"))?;
            replacements.insert(item.rel.clone(), fs::read(staged_path)?);
        }
        let archive_path = app.join(&plan.probe.package_root);
        let old_hash = sha(asar::read_header(&archive_path)?.header_json.as_bytes());
        let rebuilt = root.join("rebuilt.asar");
        let next_hash = if cfg!(target_os = "macos") {
            asar::rebuild(&archive_path, &rebuilt, &replacements)?
        } else {
            asar::append_rewrite(&archive_path, &rebuilt, &replacements)?
        };
        if let Ok(meta) = fs::metadata(&archive_path) {
            let mut perms = meta.permissions();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = perms.mode();
                if (mode & 0o200) == 0 {
                    perms.set_mode(mode | 0o200);
                    fs::set_permissions(&archive_path, perms)?;
                }
            }
            #[cfg(not(unix))]
            {
                #[allow(clippy::permissions_set_readonly_false)]
                if perms.readonly() {
                    perms.set_readonly(false);
                    fs::set_permissions(&archive_path, perms)?;
                }
            }
        }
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
        let _ = fs::remove_dir_all(root.join("staged-replacements"));
        (Some(old_hash), Some(next_hash))
    } else {
        (None, None)
    };
    let result: FinishResponse = rpc::run(json!({
        "operation": "prepare-finish",
        "source_app": source,
        "app": app,
        "data_mode": request.data_mode,
        "config": config,
        "asar_old_hash": asar_old_hash,
        "asar_hash": asar_hash,
        "staged": staged,
    }))?;
    let artifact = PreparedArtifact {
        platform,
        entry_strategy: plan.probe.entry_strategy,
        attached_pid: None,
        version: 1,
        id,
        source_app: source,
        app,
        executable,
        artifact_file: root.join("artifact.json"),
        controller_origin: origin,
        data_mode: request.data_mode,
        package_root: plan.probe.package_root,
        main_entry: plan.probe.main_entry,
        baseline: plan.probe.baseline,
        changes: result.changes,
        excluded_unsealed: result.excluded_unsealed,
    };
    launch::preflight(&artifact)?;
    private_write(
        &artifact.artifact_file,
        &serde_json::to_vec_pretty(&artifact).unwrap(),
    )?;
    Ok(artifact)
}
