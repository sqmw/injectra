use crate::{
    DataMode, PreparedArtifact,
    artifact::{ATTACHED_STRATEGY, OWNERSHIP_TAG, OwnershipRecord, PairingRecord},
    invalid, private_dir, private_write, sha,
};
use injectra_core::Result;
use injectra_platform_common::{normalize_canonical_path as canonical_path, path_starts_with};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// Generate the minimal V8 isolate loader snippet that loads an owned `bootstrap.cjs`
/// inside an attached Node/Electron isolate without embedding JS in the CLI entrypoint.
pub fn v8_bootstrap_source(bootstrap_path: &Path) -> String {
    let escaped =
        serde_json::to_string(&bootstrap_path.to_string_lossy()).expect("path serializes");
    format!(
        "(function(){{const r=(process.mainModule&&process.mainModule.require)||globalThis.require;if(typeof r!=='function')throw new Error('Node require unavailable in target isolate');return r({escaped});}})()"
    )
}

/// Materialize an owned Bootstrap runtime directory for a running process attached via Windows V8
/// without copying or mutating the target application on disk.
pub fn prepare_attached_bootstrap(
    output_root: &Path,
    executable: &Path,
    pid: u32,
) -> Result<(PreparedArtifact, PathBuf)> {
    let exe = canonical_path(executable)?;
    let source = exe
        .parent()
        .ok_or_else(|| invalid("Executable has no parent directory"))?
        .to_path_buf();
    private_dir(output_root)?;
    let output = canonical_path(output_root)?;
    if path_starts_with(&output, &source) {
        return Err(invalid("Output is inside source application"));
    }
    let id = Uuid::new_v4().to_string();
    let root = output.join(&id);
    private_dir(&root)?;
    let app = root.join("AttachedRuntime");
    let runtime_dir = app.join(".injectra");
    private_dir(&runtime_dir)?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let origin = format!("http://{}/", listener.local_addr()?);
    let key = injectra_bootstrap::random_token();
    let config = json!({"version":1,"artifact":id,"key":key,"controller_origin":origin});
    let bootstrap_path = runtime_dir.join("bootstrap.cjs");
    private_write(
        &bootstrap_path,
        injectra_bootstrap::BOOTSTRAP_SOURCE.as_bytes(),
    )?;
    private_write(
        &runtime_dir.join("evaluation.cjs"),
        injectra_bootstrap::EVALUATION_SOURCE.as_bytes(),
    )?;
    private_write(
        &runtime_dir.join("config.json"),
        &serde_json::to_vec(&config).unwrap(),
    )?;
    let platform = std::env::consts::OS.to_owned();
    let ownership = OwnershipRecord {
        owner: OWNERSHIP_TAG.into(),
        platform: platform.clone(),
        entry_strategy: Some(ATTACHED_STRATEGY.into()),
        attached_pid: Some(pid),
        id: id.clone(),
        app: app.clone(),
        source_app: source.clone(),
        data_mode: DataMode::Shared,
        controller_origin: origin.clone(),
        executable: exe.clone(),
    };
    private_write(
        &root.join("ownership.json"),
        &serde_json::to_vec(&ownership).unwrap(),
    )?;
    let pairing = PairingRecord {
        artifact: id.clone(),
        key,
    };
    private_write(
        &root.join("pairing.json"),
        &serde_json::to_vec(&pairing).unwrap(),
    )?;
    let artifact = PreparedArtifact {
        platform,
        entry_strategy: ATTACHED_STRATEGY.into(),
        attached_pid: Some(pid),
        version: 1,
        id,
        source_app: source,
        app,
        executable: exe,
        artifact_file: root.join("artifact.json"),
        controller_origin: origin,
        data_mode: DataMode::Shared,
        package_root: "AttachedRuntime".into(),
        main_entry: ".injectra/bootstrap.cjs".into(),
        baseline: BTreeMap::new(),
        changes: vec![json!({
            "path": ".injectra/bootstrap.cjs",
            "origin": "injectra",
            "reason": "Owned standalone Bootstrap runtime for verified Windows V8 attach",
            "before": Value::Null,
            "after": sha(injectra_bootstrap::BOOTSTRAP_SOURCE.as_bytes())
        })],
        excluded_unsealed: Vec::new(),
    };
    private_write(
        &artifact.artifact_file,
        &serde_json::to_vec_pretty(&artifact).unwrap(),
    )?;
    Ok((artifact, bootstrap_path))
}
