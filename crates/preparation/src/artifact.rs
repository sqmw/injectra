use crate::{ArtifactKind, DataMode, PreparedArtifact, invalid};
use injectra_core::Result;
use injectra_platform_common::{
    normalize_canonical_path as canonical_path, path_starts_with, paths_equal,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(crate) const OWNERSHIP_TAG: &str = "injectra.preparation.v1";
pub(crate) const ATTACHED_STRATEGY: &str = "windows-v8-attach";
pub(crate) const CONTROL_PLANE_BOOTSTRAP_V1: &str = "bootstrap-loopback-v1";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct OwnershipRecord {
    pub(crate) owner: String,
    #[serde(default)]
    pub(crate) platform: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) packaging: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) control_plane: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) preparer_family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) entry_strategy: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) attached_pid: Option<u32>,
    pub(crate) id: String,
    pub(crate) app: PathBuf,
    pub(crate) source_app: PathBuf,
    pub(crate) data_mode: DataMode,
    pub(crate) controller_origin: String,
    pub(crate) executable: PathBuf,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct PairingRecord {
    pub(crate) artifact: String,
    pub(crate) key: String,
}

impl PreparedArtifact {
    pub fn kind(&self) -> ArtifactKind {
        if self.entry_strategy == ATTACHED_STRATEGY
            || self.packaging.as_deref() == Some("attached-runtime")
        {
            ArtifactKind::AttachedRuntime
        } else if self.is_windows_artifact() {
            ArtifactKind::DerivedWindows
        } else {
            ArtifactKind::DerivedMacOs
        }
    }

    pub fn load(path: &Path) -> Result<Self> {
        let path = canonical_path(path)?;
        let artifact: Self =
            serde_json::from_slice(&fs::read(&path)?).map_err(|e| invalid(e.to_string()))?;
        if !paths_equal(&artifact.artifact_file, &path) || artifact.version != 1 {
            return Err(invalid("Invalid artifact identity/version"));
        }
        artifact.verify()?;
        Ok(artifact)
    }

    pub fn root(&self) -> &Path {
        self.artifact_file.parent().expect("verified artifact root")
    }

    pub fn is_windows_artifact(&self) -> bool {
        if let Some(pkg) = self.packaging.as_deref() {
            return pkg == "windows-dir";
        }
        if !self.platform.is_empty() {
            self.platform == "windows"
        } else {
            self.app.file_name().and_then(|s| s.to_str()) == Some("PreparedApp")
        }
    }

    pub fn verify(&self) -> Result<()> {
        let root = self.artifact_file.parent().ok_or("Missing artifact root")?;
        let owner: OwnershipRecord =
            serde_json::from_slice(&fs::read(root.join("ownership.json"))?)
                .map_err(|e| invalid(e.to_string()))?;
        let common_mismatch = owner.owner != OWNERSHIP_TAG
            || owner.id != self.id
            || !paths_equal(&owner.app, &self.app)
            || !paths_equal(&owner.source_app, &self.source_app)
            || owner.controller_origin != self.controller_origin
            || owner.data_mode != self.data_mode
            || !paths_equal(&owner.executable, &self.executable)
            || paths_equal(&self.app, &self.source_app)
            || fs::symlink_metadata(&self.app)?.file_type().is_symlink();
        if common_mismatch {
            return Err(invalid("Artifact ownership mismatch"));
        }
        if let Some(spec) = &self.launch
            && !paths_equal(&spec.executable, &self.executable)
        {
            return Err(invalid("Artifact launch executable mismatch"));
        }
        match self.kind() {
            ArtifactKind::AttachedRuntime => {
                if !paths_equal(&self.app, &root.join("AttachedRuntime"))
                    || self.attached_pid.is_none()
                    || owner.attached_pid != self.attached_pid
                {
                    return Err(invalid("Attached runtime artifact ownership mismatch"));
                }
            }
            ArtifactKind::DerivedWindows => {
                if !paths_equal(&self.app, &root.join("PreparedApp"))
                    || !path_starts_with(&self.executable, &self.app)
                    || !self.executable.is_file()
                {
                    return Err(invalid("Windows artifact layout mismatch"));
                }
            }
            ArtifactKind::DerivedMacOs => {
                if !paths_equal(&self.app, &root.join("Prepared.app"))
                    || self
                        .executable
                        .parent()
                        .is_none_or(|p| !paths_equal(p, &self.app.join("Contents/MacOS")))
                {
                    return Err(invalid("macOS artifact layout mismatch"));
                }
            }
        }
        if !self.controller_origin.starts_with("http://127.0.0.1:")
            || !self.controller_origin.ends_with('/')
            || self.controller_origin[17..self.controller_origin.len() - 1]
                .parse::<u16>()
                .ok()
                .filter(|p| *p > 0)
                .is_none()
        {
            return Err(invalid("Invalid loopback controller address"));
        }
        Ok(())
    }

    pub fn bridge_key(&self) -> Result<String> {
        self.verify()?;
        let pairing: PairingRecord =
            serde_json::from_slice(&fs::read(self.root().join("pairing.json"))?)
                .map_err(|e| invalid(e.to_string()))?;
        if pairing.artifact != self.id || pairing.key.is_empty() {
            return Err(invalid("Pairing mismatch"));
        }
        Ok(pairing.key)
    }
}
