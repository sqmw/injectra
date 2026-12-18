//! Declarative session acquisition descriptors decoupled from full host binary scans.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

fn default_true() -> bool {
    true
}

fn default_wait_ms() -> u64 {
    15_000
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DataDirPolicy {
    IsolatedSandbox {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dir: Option<PathBuf>,
    },
    UserProfile {
        #[serde(default = "default_true")]
        allow_attach_running: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum AcquisitionSpec {
    LoopbackCdp {
        data_policy: DataDirPolicy,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        extra_args: Vec<String>,
        #[serde(default = "default_wait_ms")]
        wait_ms: u64,
    },
    GeckoBidi {
        data_policy: DataDirPolicy,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        extra_args: Vec<String>,
        #[serde(default = "default_wait_ms")]
        wait_ms: u64,
    },
    AttachWebview2 {
        #[serde(default = "default_wait_ms")]
        wait_ms: u64,
    },
    FridaSession {
        route: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gadget: Option<PathBuf>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        launcher: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        extra_args: Vec<String>,
    },
}

impl AcquisitionSpec {
    pub fn route_name(&self) -> &str {
        match self {
            Self::LoopbackCdp { .. } => "cdp",
            Self::GeckoBidi { .. } => "gecko-bidi",
            Self::AttachWebview2 { .. } => "webview2",
            Self::FridaSession { route, .. } => route.as_str(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AcquiredSessionDescriptor {
    pub route: String,
    pub backend: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_file: Option<PathBuf>,
    pub executable: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_data_dir: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_file: Option<PathBuf>,
    pub spawned_new_process: bool,
    pub ready: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_transient_fields_in_acquisition_and_data_policy() {
        let with_port = r#"{
            "kind": "loopback-cdp",
            "port": 9222,
            "data_policy": { "mode": "user-profile", "allow_attach_running": true }
        }"#;
        assert!(serde_json::from_str::<AcquisitionSpec>(with_port).is_err());

        let with_pid = r#"{
            "kind": "attach-webview2",
            "pid": 4242,
            "wait_ms": 5000
        }"#;
        assert!(serde_json::from_str::<AcquisitionSpec>(with_pid).is_err());

        let with_target_id = r#"{
            "mode": "user-profile",
            "target_id": "PAGE-1"
        }"#;
        assert!(serde_json::from_str::<DataDirPolicy>(with_target_id).is_err());

        let valid = r#"{
            "kind": "loopback-cdp",
            "data_policy": { "mode": "user-profile", "allow_attach_running": true }
        }"#;
        let parsed: AcquisitionSpec = serde_json::from_str(valid).unwrap();
        assert_eq!(parsed.route_name(), "cdp");
    }
}
