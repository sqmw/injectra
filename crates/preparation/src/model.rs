use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DataMode {
    Shared,
    Isolated,
}

/// Closed set of preparation families supported by `crates/preparation`.
/// Expanding this enum requires a matching D-010 registration in `scripts/adaptation-strategies.mjs`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum PreparerKind {
    ElectronEntry,
}

impl PreparerKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ElectronEntry => "electron-entry",
        }
    }
}

/// Strict three-way identification result ensuring matched unsupported hosts never fall through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeOutcome<T> {
    NotApplicable,
    Unsupported { reason: String },
    Matched(T),
}

/// Strategy-declared launch parameters decoupled from `launch.rs`.
/// Any `{profile}` token inside `isolated_args` is substituted with the isolated profile path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchSpec {
    pub executable: PathBuf,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub isolated_args: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_args: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PrepareRequest {
    pub source_app: PathBuf,
    pub output_root: PathBuf,
    pub data_mode: DataMode,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Probe {
    pub source_app: PathBuf,
    pub executable: PathBuf,
    pub bundle_id: String,
    pub version: String,
    pub layout: String,
    pub package_root: String,
    pub main_entry: String,
    pub sandboxed: bool,
    pub baseline: BTreeMap<String, String>,
    pub integrity_digest: bool,
    pub entry_strategy: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PreparationPlan {
    pub probe: Probe,
    pub changes: Vec<Value>,
    pub data_mode: DataMode,
    pub signing_policy: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactKind {
    DerivedMacOs,
    DerivedWindows,
    AttachedRuntime,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PreparedArtifact {
    #[serde(default)]
    pub platform: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packaging: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control_plane: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preparer_family: Option<String>,
    #[serde(default)]
    pub entry_strategy: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attached_pid: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch: Option<LaunchSpec>,
    pub version: u32,
    pub id: String,
    pub source_app: PathBuf,
    pub app: PathBuf,
    pub executable: PathBuf,
    pub artifact_file: PathBuf,
    pub controller_origin: String,
    pub data_mode: DataMode,
    pub package_root: String,
    pub main_entry: String,
    pub baseline: BTreeMap<String, String>,
    pub changes: Vec<Value>,
    pub excluded_unsealed: Vec<String>,
}
