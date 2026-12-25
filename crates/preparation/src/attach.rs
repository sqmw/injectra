use crate::{
    DataMode, PreparedArtifact,
    artifact::{ATTACHED_STRATEGY, CONTROL_PLANE_BOOTSTRAP_V1},
    invalid,
    workspace::{ArtifactWorkspace, WorkspaceAllocSpec, private_dir, private_write, sha},
};
use injectra_core::Result;
use injectra_platform_common::normalize_canonical_path as canonical_path;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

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
    let ws = ArtifactWorkspace::allocate(WorkspaceAllocSpec {
        source_app: &source,
        output_root,
        app_dirname: "AttachedRuntime",
        rel_executable: &exe,
        data_mode: DataMode::Shared,
        packaging: "attached-runtime",
        control_plane: CONTROL_PLANE_BOOTSTRAP_V1,
        preparer_family: ATTACHED_STRATEGY,
        entry_strategy: Some(ATTACHED_STRATEGY),
        attached_pid: Some(pid),
    })?;
    let runtime_dir = ws.app.join(".injectra");
    private_dir(&runtime_dir)?;
    let config = json!({
        "version": 1,
        "artifact": ws.id,
        "key": ws.bridge_key,
        "controller_origin": ws.controller_origin,
    });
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
    let artifact = PreparedArtifact {
        platform: ws.platform,
        packaging: Some("attached-runtime".into()),
        control_plane: Some(CONTROL_PLANE_BOOTSTRAP_V1.into()),
        preparer_family: Some(ATTACHED_STRATEGY.into()),
        entry_strategy: ATTACHED_STRATEGY.into(),
        attached_pid: Some(pid),
        launch: None,
        version: 1,
        id: ws.id,
        source_app: ws.source_app,
        app: ws.app,
        executable: ws.executable,
        artifact_file: ws.root.join("artifact.json"),
        controller_origin: ws.controller_origin,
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
