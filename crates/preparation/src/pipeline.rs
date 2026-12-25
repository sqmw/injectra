//! Four-stage pure-Rust preparation orchestrator: Identify -> Stage/Copy -> Patch -> Finalize.
use crate::{
    PreparationPlan, PrepareRequest, PreparedArtifact, PreparerKind, ProbeOutcome, launch,
    strategies::electron::{self, ElectronProbe},
    workspace::{ArtifactWorkspace, WorkspaceAllocSpec, private_write},
};
use injectra_core::{Error, ErrorKind, Result};
use serde_json::json;
use std::path::Path;

const PREPARER_ORDER: &[PreparerKind] = &[PreparerKind::ElectronEntry];

enum IdentifiedTarget {
    Electron(ElectronProbe),
}

/// Identify a source application across the closed `PreparerKind` order.
/// A `ProbeOutcome::Unsupported` result from a matched engine immediately stops dispatch
/// and never falls through to subsequent preparers.
fn identify(source_app: &Path) -> Result<IdentifiedTarget> {
    for &kind in PREPARER_ORDER {
        match kind {
            PreparerKind::ElectronEntry => match electron::probe(source_app)? {
                ProbeOutcome::Matched(probe) => return Ok(IdentifiedTarget::Electron(probe)),
                ProbeOutcome::Unsupported { reason } => {
                    return Err(Error::prepare(ErrorKind::Unsupported, reason));
                }
                ProbeOutcome::NotApplicable => {}
            },
        }
    }
    Err(Error::prepare(
        ErrorKind::Unsupported,
        "Unsupported: no preparation strategy applies to target application",
    ))
}

pub fn plan(request: &PrepareRequest) -> Result<PreparationPlan> {
    match identify(&request.source_app)? {
        IdentifiedTarget::Electron(probe) => {
            probe.validate_data_mode(request.data_mode)?;
            Ok(probe.plan_payload(request.data_mode))
        }
    }
}

pub fn prepare(request: &PrepareRequest) -> Result<PreparedArtifact> {
    // Stage 1: Identify & validate before creating any output directory.
    let IdentifiedTarget::Electron(probe) = identify(&request.source_app)?;
    probe.validate_data_mode(request.data_mode)?;

    // Stage 2: Allocate owned workspace outside source_app and copy target payload.
    let rel_exe = probe.rel_executable();
    let ws = ArtifactWorkspace::allocate(WorkspaceAllocSpec {
        source_app: &probe.public.source_app,
        output_root: &request.output_root,
        app_dirname: probe.app_dirname(),
        rel_executable: &rel_exe,
        data_mode: request.data_mode,
        packaging: probe.packaging_id(),
        control_plane: electron::control_plane(),
        preparer_family: PreparerKind::ElectronEntry.as_str(),
        entry_strategy: Some(&probe.public.entry_strategy),
        attached_pid: None,
    })?;
    let excluded_unsealed = electron::stage_copy(&probe, &ws.app)?;

    // Stage 3: Build and apply package replacements (pure-Rust ASAR or directory write).
    let config = json!({
        "version": 1,
        "artifact": ws.id,
        "key": ws.bridge_key,
        "controller_origin": ws.controller_origin,
    });
    let replacements = electron::build_replacements(&probe, &config)?;
    let (asar_old_hash, asar_hash, mut changes) =
        electron::apply_patches(&probe, &ws.root, &ws.app, &replacements)?;

    // Stage 4: Platform integrity & signing finalize, baseline re-check, and preflight proof.
    let extra_changes = electron::finalize(
        &probe,
        &ws.app,
        asar_old_hash.as_deref(),
        asar_hash.as_deref(),
    )?;
    electron::verify_source_baseline_unchanged(&probe)?;
    changes.extend(extra_changes);

    let launch_spec = probe.launch_spec(ws.executable.clone());
    let artifact = PreparedArtifact {
        platform: ws.platform,
        packaging: Some(probe.packaging_id().to_owned()),
        control_plane: Some(electron::control_plane().to_owned()),
        preparer_family: Some(PreparerKind::ElectronEntry.as_str().to_owned()),
        entry_strategy: probe.public.entry_strategy,
        attached_pid: None,
        launch: Some(launch_spec),
        version: 1,
        id: ws.id,
        source_app: ws.source_app,
        app: ws.app,
        executable: ws.executable,
        artifact_file: ws.root.join("artifact.json"),
        controller_origin: ws.controller_origin,
        data_mode: request.data_mode,
        package_root: probe.public.package_root,
        main_entry: probe.public.main_entry,
        baseline: probe.public.baseline,
        changes,
        excluded_unsealed,
    };
    launch::preflight(&artifact)?;
    private_write(
        &artifact.artifact_file,
        &serde_json::to_vec_pretty(&artifact).unwrap(),
    )?;
    Ok(artifact)
}
