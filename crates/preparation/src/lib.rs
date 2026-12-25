//! Generic Electron (CJS & ESM) dev-entry preparation across macOS and Windows; only a new owned copy is mutated.
mod artifact;
mod attach;
mod launch;
mod model;
mod packaging;
mod pipeline;
mod rpc;
mod strategies;
mod workspace;

pub use attach::{prepare_attached_bootstrap, v8_bootstrap_source};
pub use injectra_asar as asar;
pub use launch::launch;
pub use model::*;
pub use pipeline::{plan, prepare};

use injectra_core::{Error, ErrorKind};

pub(crate) fn invalid(message: impl Into<String>) -> Error {
    Error::prepare(ErrorKind::InvalidInput, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use uuid::Uuid;

    #[test]
    fn attached_bootstrap_artifact_roundtrips_and_verifies_ownership() {
        let tmp = std::env::temp_dir().join(format!("injectra-attach-prep-{}", Uuid::new_v4()));
        let app_dir = tmp.join("app");
        let out_dir = tmp.join("out");
        fs::create_dir_all(&app_dir).unwrap();
        let fake_exe = app_dir.join("Host.exe");
        fs::write(&fake_exe, b"MZ").unwrap();

        let (artifact, bootstrap) = prepare_attached_bootstrap(&out_dir, &fake_exe, 4242).unwrap();
        assert_eq!(artifact.kind(), ArtifactKind::AttachedRuntime);
        assert_eq!(artifact.packaging.as_deref(), Some("attached-runtime"));
        assert_eq!(
            artifact.control_plane.as_deref(),
            Some("bootstrap-loopback-v1")
        );
        assert_eq!(artifact.entry_strategy, "windows-v8-attach");
        assert_eq!(artifact.attached_pid, Some(4242));
        assert!(bootstrap.is_file());
        let snippet = v8_bootstrap_source(&bootstrap);
        assert!(snippet.contains("bootstrap.cjs"));
        let loaded = PreparedArtifact::load(&artifact.artifact_file).unwrap();
        assert_eq!(loaded.id, artifact.id);
        assert_eq!(loaded.attached_pid, Some(4242));
        assert!(!loaded.bridge_key().unwrap().is_empty());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn legacy_v1_artifact_without_additive_fields_loads_and_verifies() {
        let tmp = std::env::temp_dir().join(format!("injectra-legacy-v1-{}", Uuid::new_v4()));
        let src = tmp.join("Source.app");
        let root = tmp.join("art");
        let app = root.join("Prepared.app");
        let exe = app.join("Contents/MacOS/Demo");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, b"#!/bin/sh\n").unwrap();

        let src_canon = src.canonicalize().unwrap();
        let root_canon = root.canonicalize().unwrap();
        let app_canon = root_canon.join("Prepared.app");
        let exe_canon = app_canon.join("Contents/MacOS/Demo");
        let art_file = root_canon.join("artifact.json");

        // Legacy v1 ownership.json & artifact.json omit packaging, control_plane, preparer_family, launch.
        fs::write(
            root_canon.join("ownership.json"),
            serde_json::to_vec(&json!({
                "owner": "injectra.preparation.v1",
                "platform": "macos",
                "id": "legacy-id",
                "app": app_canon,
                "source_app": src_canon,
                "data_mode": "isolated",
                "controller_origin": "http://127.0.0.1:45678/",
                "executable": exe_canon,
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            root_canon.join("pairing.json"),
            serde_json::to_vec(&json!({
                "artifact": "legacy-id",
                "key": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            &art_file,
            serde_json::to_vec(&json!({
                "platform": "macos",
                "entry_strategy": "cjs-insert",
                "version": 1,
                "id": "legacy-id",
                "source_app": src_canon,
                "app": app_canon,
                "executable": exe_canon,
                "artifact_file": art_file,
                "controller_origin": "http://127.0.0.1:45678/",
                "data_mode": "isolated",
                "package_root": "Contents/Resources/app",
                "main_entry": "main.js",
                "baseline": {},
                "changes": [],
                "excluded_unsealed": [],
            }))
            .unwrap(),
        )
        .unwrap();

        let loaded = PreparedArtifact::load(&art_file).unwrap();
        assert_eq!(loaded.kind(), ArtifactKind::DerivedMacOs);
        assert!(loaded.packaging.is_none());
        assert!(loaded.launch.is_none());
        assert_eq!(loaded.bridge_key().unwrap().len(), 64);

        let _ = fs::remove_dir_all(&tmp);
    }
}
