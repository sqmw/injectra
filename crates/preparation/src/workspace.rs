//! Concrete non-overridable safety core for derived-copy artifact allocation and ownership.
use crate::{
    DataMode,
    artifact::{OWNERSHIP_TAG, OwnershipRecord, PairingRecord},
    invalid,
};
use injectra_core::Result;
use injectra_platform_common::{normalize_canonical_path as canonical_path, path_starts_with};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub(crate) fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(crate) fn file_sha(path: &Path) -> Result<String> {
    Ok(sha(&fs::read(path)?))
}

pub(crate) fn private_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

pub(crate) fn private_write(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::fs::OpenOptions;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

/// Ensure an owned derived-copy file is writable without granting world-write on Unix.
pub(crate) fn ensure_writable(path: &Path) -> Result<()> {
    let Ok(meta) = fs::metadata(path) else {
        return Ok(());
    };
    let mut perms = meta.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = perms.mode();
        if (mode & 0o200) == 0 {
            perms.set_mode(mode | 0o200);
            fs::set_permissions(path, perms)?;
        }
    }
    #[cfg(not(unix))]
    {
        #[allow(clippy::permissions_set_readonly_false)]
        if perms.readonly() {
            perms.set_readonly(false);
            fs::set_permissions(path, perms)?;
        }
    }
    Ok(())
}

pub(crate) struct WorkspaceAllocSpec<'a> {
    pub(crate) source_app: &'a Path,
    pub(crate) output_root: &'a Path,
    pub(crate) app_dirname: &'a str,
    pub(crate) rel_executable: &'a Path,
    pub(crate) data_mode: DataMode,
    pub(crate) packaging: &'a str,
    pub(crate) control_plane: &'a str,
    pub(crate) preparer_family: &'a str,
    pub(crate) entry_strategy: Option<&'a str>,
    pub(crate) attached_pid: Option<u32>,
}

/// Owned artifact root created strictly outside the source application.
pub(crate) struct ArtifactWorkspace {
    pub(crate) id: String,
    pub(crate) platform: String,
    pub(crate) root: PathBuf,
    pub(crate) app: PathBuf,
    pub(crate) source_app: PathBuf,
    pub(crate) executable: PathBuf,
    pub(crate) controller_origin: String,
    pub(crate) bridge_key: String,
}

impl ArtifactWorkspace {
    pub(crate) fn allocate(spec: WorkspaceAllocSpec<'_>) -> Result<Self> {
        let source_app = canonical_path(spec.source_app)?;
        if path_starts_with(spec.output_root, &source_app) {
            return Err(invalid("Output is inside source application"));
        }
        private_dir(spec.output_root)?;
        let output = canonical_path(spec.output_root)?;
        if path_starts_with(&output, &source_app) {
            return Err(invalid("Output is inside source application"));
        }
        let id = Uuid::new_v4().to_string();
        let root = output.join(&id);
        private_dir(&root)?;
        let platform = std::env::consts::OS.to_owned();
        let app = root.join(spec.app_dirname);
        let executable = if spec.attached_pid.is_some() {
            canonical_path(spec.rel_executable)?
        } else {
            app.join(spec.rel_executable)
        };
        // Select port once and persist in owned config; dev reports conflicts rather than rotating.
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        let controller_origin = format!("http://{}/", listener.local_addr()?);
        let bridge_key = injectra_bootstrap::random_token();
        let ownership = OwnershipRecord {
            owner: OWNERSHIP_TAG.into(),
            platform: platform.clone(),
            packaging: Some(spec.packaging.to_owned()),
            control_plane: Some(spec.control_plane.to_owned()),
            preparer_family: Some(spec.preparer_family.to_owned()),
            entry_strategy: spec.entry_strategy.map(str::to_owned),
            attached_pid: spec.attached_pid,
            id: id.clone(),
            app: app.clone(),
            source_app: source_app.clone(),
            data_mode: spec.data_mode,
            controller_origin: controller_origin.clone(),
            executable: executable.clone(),
        };
        private_write(
            &root.join("ownership.json"),
            &serde_json::to_vec(&ownership).unwrap(),
        )?;
        let pairing = PairingRecord {
            artifact: id.clone(),
            key: bridge_key.clone(),
        };
        private_write(
            &root.join("pairing.json"),
            &serde_json::to_vec(&pairing).unwrap(),
        )?;
        Ok(Self {
            id,
            platform,
            root,
            app,
            source_app,
            executable,
            controller_origin,
            bridge_key,
        })
    }
}
