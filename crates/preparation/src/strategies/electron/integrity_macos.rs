//! Pure-Rust macOS Electron Framework discovery and Fuse v2 `ElectronAsarIntegrity` 34B digest patching.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use crate::{invalid, workspace::ensure_writable};
use injectra_core::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, io::Read, path::Path, process::Command};

const FUSE_V2_SENTINEL: &[u8] = b"AGbevlPCksUGKNL8TSn7wGmJEuJsXb2A";
const SLOT_LEN: usize = 34;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct MacOsAsarIntegrityEntry {
    pub(crate) algorithm: String,
    pub(crate) hash: String,
}

#[derive(Clone, Debug)]
pub(crate) struct ElectronFrameworkRef {
    pub(crate) bundle_rel: String,
    pub(crate) executable_rel: String,
}

#[derive(Clone, Debug)]
pub(crate) struct MacOsIntegrityPatch {
    pub(crate) framework_bundle_rel: String,
    pub(crate) slots_patched: usize,
}

fn read_plist_string(plist: &Path, key: &str) -> Option<String> {
    let out = Command::new("/usr/bin/plutil")
        .args(["-extract", key, "raw", "-o", "-"])
        .arg(plist)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

/// Extract `ElectronAsarIntegrity` from an XML or binary `Info.plist` without failing on unrelated
/// `<data>` keys elsewhere in the plist.
pub(crate) fn read_asar_integrity_plist(
    info_plist: &Path,
) -> Result<BTreeMap<String, MacOsAsarIntegrityEntry>> {
    let out = Command::new("/usr/bin/plutil")
        .args(["-extract", "ElectronAsarIntegrity", "json", "-o", "-"])
        .arg(info_plist)
        .output()?;
    if !out.status.success() {
        return Ok(BTreeMap::new());
    }
    serde_json::from_slice(&out.stdout)
        .map_err(|e| invalid(format!("Invalid ElectronAsarIntegrity plist metadata: {e}")))
}

/// Locate the unique Electron framework bundle (`CFBundleIdentifier == com.github.Electron.framework`).
pub(crate) fn locate_electron_framework(app: &Path) -> Result<Option<ElectronFrameworkRef>> {
    let canonical_app = fs::canonicalize(app)?;
    let frameworks_dir = canonical_app.join("Contents/Frameworks");
    let Ok(entries) = fs::read_dir(&frameworks_dir) else {
        return Ok(None);
    };
    let mut candidates = Vec::new();
    for entry in entries.flatten() {
        let bundle = entry.path();
        if bundle.extension().and_then(|s| s.to_str()) != Some("framework") || !bundle.is_dir() {
            continue;
        }
        let meta = bundle.join("Resources/Info.plist");
        if !meta.is_file() {
            continue;
        }
        if read_plist_string(&meta, "CFBundleIdentifier").as_deref()
            != Some("com.github.Electron.framework")
        {
            continue;
        }
        let exe_name = read_plist_string(&meta, "CFBundleExecutable").unwrap_or_default();
        let executable = bundle.join(&exe_name);
        let Ok(resolved_exe) = fs::canonicalize(&executable) else {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "Unsupported: invalid Electron framework executable",
            ));
        };
        if !resolved_exe.is_file() || !resolved_exe.starts_with(&canonical_app) {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "Unsupported: invalid Electron framework executable",
            ));
        }
        let bundle_rel = bundle
            .strip_prefix(&canonical_app)
            .map_err(|_| invalid("Framework escapes app"))?
            .to_string_lossy()
            .into_owned();
        let executable_rel = executable
            .strip_prefix(&canonical_app)
            .map_err(|_| invalid("Framework executable escapes app"))?
            .to_string_lossy()
            .into_owned();
        candidates.push(ElectronFrameworkRef {
            bundle_rel,
            executable_rel,
        });
    }
    match candidates.len() {
        0 => Ok(None),
        1 => Ok(Some(candidates.remove(0))),
        _ => Err(Error::prepare(
            ErrorKind::Unsupported,
            "Unsupported: expected one Electron framework identity",
        )),
    }
}

/// Compute the 32-byte Fuse v2 digest over sorted `ElectronAsarIntegrity` entries.
pub(crate) fn compute_integrity_digest(
    entries: &BTreeMap<String, MacOsAsarIntegrityEntry>,
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    for (name, entry) in entries {
        hasher.update(name.as_bytes());
        hasher.update(entry.algorithm.as_bytes());
        hasher.update(entry.hash.as_bytes());
    }
    hasher.finalize().into()
}

/// Streaming read-only scan for the Fuse v2 sentinel without allocating the entire 200 MB framework.
pub(crate) fn binary_has_fuse_v2_sentinel(path: &Path) -> Result<bool> {
    let mut file = fs::File::open(path)?;
    let overlap = FUSE_V2_SENTINEL.len();
    let mut buf = vec![0u8; 1024 * 1024 + overlap];
    let mut carry = 0usize;
    loop {
        let n = file.read(&mut buf[carry..])?;
        if n == 0 {
            return Ok(false);
        }
        let valid = carry + n;
        if find_subslice(&buf[..valid], FUSE_V2_SENTINEL).is_some() {
            return Ok(true);
        }
        let keep = valid.min(overlap.saturating_sub(1));
        if keep > 0 {
            buf.copy_within(valid - keep..valid, 0);
        }
        carry = keep;
    }
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    let m = needle.len();
    if m == 0 {
        return Some(0);
    }
    if haystack.len() < m {
        return None;
    }
    let last = m - 1;
    let last_byte = needle[last];
    let mut shift = [m; 256];
    for (idx, &b) in needle[..last].iter().enumerate() {
        shift[usize::from(b)] = last - idx;
    }
    let mut i = 0usize;
    let limit = haystack.len() - m;
    while i <= limit {
        let end = haystack[i + last];
        if end == last_byte && &haystack[i..i + m] == needle {
            return Some(i);
        }
        i += shift[usize::from(end)];
    }
    None
}

/// Patch all 34-byte Fuse v2 `ElectronAsarIntegrity` digest slots in `data` in place.
/// Validates every slot is either all zeros or `[0x01, 0x01, ..previous_digest]`.
pub(crate) fn patch_fuse_v2_bytes(
    data: &mut [u8],
    previous_integrity: &BTreeMap<String, MacOsAsarIntegrityEntry>,
    next_integrity: &BTreeMap<String, MacOsAsarIntegrityEntry>,
) -> Result<Option<(Vec<usize>, String)>> {
    let mut positions = Vec::new();
    let mut cursor = 0usize;
    let mut expected_prev: Option<[u8; SLOT_LEN]> = None;

    while cursor + FUSE_V2_SENTINEL.len() <= data.len() {
        let Some(rel) = find_subslice(&data[cursor..], FUSE_V2_SENTINEL) else {
            break;
        };
        let at = cursor + rel + FUSE_V2_SENTINEL.len();
        if at + SLOT_LEN > data.len() {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "Unsupported integrity digest slot format",
            ));
        }
        let slot = &data[at..at + SLOT_LEN];
        let prev = expected_prev.get_or_insert_with(|| {
            let digest = compute_integrity_digest(previous_integrity);
            let mut full = [0u8; SLOT_LEN];
            full[0] = 0x01;
            full[1] = 0x01;
            full[2..].copy_from_slice(&digest);
            full
        });
        if slot != [0u8; SLOT_LEN] && slot != prev.as_slice() {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                "Unsupported integrity digest slot format or baseline",
            ));
        }
        positions.push(at);
        cursor = at + SLOT_LEN;
    }

    if positions.is_empty() || next_integrity.is_empty() {
        return Ok(None);
    }
    let next_digest = compute_integrity_digest(next_integrity);
    let mut encoded = [0u8; SLOT_LEN];
    encoded[0] = 0x01;
    encoded[1] = 0x01;
    encoded[2..].copy_from_slice(&next_digest);
    for &at in &positions {
        data[at..at + SLOT_LEN].copy_from_slice(&encoded);
    }
    let mut hex = String::with_capacity(64);
    for b in next_digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok(Some((positions, hex)))
}

/// Patch the copied `Electron Framework` executable inside `dest_app` if Fuse v2 slots exist.
pub(crate) fn patch_derived_framework_integrity(
    dest_app: &Path,
    framework: &ElectronFrameworkRef,
    has_fuse_v2_sentinel: bool,
    previous_integrity: &BTreeMap<String, MacOsAsarIntegrityEntry>,
    next_integrity: &BTreeMap<String, MacOsAsarIntegrityEntry>,
) -> Result<Option<MacOsIntegrityPatch>> {
    if !has_fuse_v2_sentinel || next_integrity.is_empty() {
        return Ok(None);
    }
    let fw_exe = dest_app.join(&framework.executable_rel);
    if !fw_exe.is_file() {
        return Ok(None);
    }
    let mut data = fs::read(&fw_exe)?;
    let Some((slots, _digest_hex)) =
        patch_fuse_v2_bytes(&mut data, previous_integrity, next_integrity)?
    else {
        return Ok(None);
    };
    ensure_writable(&fw_exe)?;
    fs::write(&fw_exe, &data)?;
    Ok(Some(MacOsIntegrityPatch {
        framework_bundle_rel: framework.bundle_rel.clone(),
        slots_patched: slots.len(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn integrity_map(hash: &str) -> BTreeMap<String, MacOsAsarIntegrityEntry> {
        let mut map = BTreeMap::new();
        map.insert(
            "Resources/app.asar".into(),
            MacOsAsarIntegrityEntry {
                algorithm: "SHA256".into(),
                hash: hash.into(),
            },
        );
        map
    }

    #[test]
    fn patches_zeroed_and_previous_digest_fuse_v2_slots_and_rejects_tampered() {
        let prev = integrity_map("aaaa");
        let next = integrity_map("bbbb");
        let prev_digest = compute_integrity_digest(&prev);
        let next_digest = compute_integrity_digest(&next);

        let mut blob = vec![0x90u8; 64];
        blob.extend_from_slice(FUSE_V2_SENTINEL);
        blob.extend_from_slice(&[0u8; SLOT_LEN]); // zeroed slot
        blob.extend_from_slice(&[0x55u8; 16]);
        blob.extend_from_slice(FUSE_V2_SENTINEL);
        blob.extend_from_slice(&[0x01, 0x01]);
        blob.extend_from_slice(&prev_digest); // previous baseline slot
        blob.extend_from_slice(&[0xaa; 32]);

        let (slots, hex) = patch_fuse_v2_bytes(&mut blob, &prev, &next)
            .unwrap()
            .unwrap();
        assert_eq!(slots.len(), 2);
        assert_eq!(hex.len(), 64);
        for at in slots {
            assert_eq!(&blob[at..at + 2], &[0x01, 0x01]);
            assert_eq!(&blob[at + 2..at + SLOT_LEN], &next_digest);
        }

        // Tampered slot must fail closed as Unsupported.
        let mut bad = vec![0u8; 16];
        bad.extend_from_slice(FUSE_V2_SENTINEL);
        bad.extend_from_slice(&[0x01, 0x01]);
        bad.extend_from_slice(&[0xde; 32]);
        assert_eq!(
            patch_fuse_v2_bytes(&mut bad, &prev, &next)
                .unwrap_err()
                .kind,
            ErrorKind::Unsupported
        );
    }
}
