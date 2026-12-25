//! Generic Electron (CJS & ESM) dev-entry preparation across macOS and Windows; only a new owned copy is mutated.
mod artifact;
mod attach;
mod launch;
mod model;
mod prepare;
mod rpc;

pub use attach::{prepare_attached_bootstrap, v8_bootstrap_source};
pub use injectra_asar as asar;
pub use launch::launch;
pub use model::*;
pub use prepare::{plan, prepare};

use injectra_core::{Error, ErrorKind, Result};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};

pub(crate) fn invalid(message: impl Into<String>) -> Error {
    Error::prepare(ErrorKind::InvalidInput, message)
}

pub(crate) fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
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

#[cfg(test)]
mod tests {
    use super::*;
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
}
