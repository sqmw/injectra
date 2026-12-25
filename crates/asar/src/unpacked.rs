use crate::{
    format::{encode_pickle_header, is_safe_relative, unpacked_dir},
    integrity::{DEFAULT_BLOCK_SIZE, sha256_hex, stream_copy_with_integrity},
};
use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_common::{normalize_canonical_path, path_starts_with};
use serde_json::{Map, Value, json};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

pub(crate) fn validate_internal_symlink(root_real: &Path, link_path: &Path) -> Result<PathBuf> {
    let raw_target = fs::read_link(link_path)?;
    let resolved = normalize_canonical_path(link_path)?;
    if !path_starts_with(&resolved, root_real) {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            format!(
                "Symlink resolves outside archive root: {}",
                link_path.display()
            ),
        ));
    }
    Ok(raw_target)
}

pub(crate) fn copy_dir_preserving_links(
    src_root_real: &Path,
    src: &Path,
    dst: &Path,
) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let meta = fs::symlink_metadata(&from)?;
        if meta.file_type().is_symlink() {
            let raw_target = validate_internal_symlink(src_root_real, &from)?;
            #[cfg(unix)]
            {
                if fs::symlink_metadata(&to).is_ok() {
                    let _ = fs::remove_file(&to);
                }
                std::os::unix::fs::symlink(&raw_target, &to)?;
            }
            #[cfg(not(unix))]
            {
                let _ = raw_target;
                return Err(Error::prepare(
                    ErrorKind::Unsupported,
                    "Symlink inside .asar.unpacked is unsupported on this host",
                ));
            }
        } else if meta.is_dir() {
            copy_dir_preserving_links(src_root_real, &from, &to)?;
        } else {
            fs::copy(&from, &to)?;
            #[cfg(unix)]
            {
                fs::set_permissions(&to, meta.permissions())?;
            }
        }
    }
    Ok(())
}

pub(crate) fn copy_unpacked_if_present(
    source: &Path,
    destination: &Path,
) -> Result<(PathBuf, PathBuf)> {
    let src_unpacked = unpacked_dir(source);
    let dst_unpacked = unpacked_dir(destination);
    if src_unpacked.is_dir() {
        let src_unpacked_real = normalize_canonical_path(&src_unpacked)?;
        copy_dir_preserving_links(&src_unpacked_real, &src_unpacked_real, &dst_unpacked)?;
    }
    Ok((src_unpacked, dst_unpacked))
}

fn is_executable_meta(meta: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        (meta.permissions().mode() & 0o111) != 0
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        false
    }
}

fn pack_dir_recursive(
    root_real: &Path,
    dir: &Path,
    payload_out: &mut File,
    next_offset: &mut u64,
) -> Result<Value> {
    let mut files_map = Map::new();
    let mut entries: Vec<fs::DirEntry> = fs::read_dir(dir)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry
            .file_name()
            .to_str()
            .map(str::to_owned)
            .ok_or_else(|| {
                Error::prepare(ErrorKind::InvalidInput, "Non-UTF8 path inside ASAR source")
            })?;
        let full = entry.path();
        let meta = fs::symlink_metadata(&full)?;
        if meta.file_type().is_symlink() {
            let _ = validate_internal_symlink(root_real, &full)?;
            let target_real = normalize_canonical_path(&full)?;
            let rel = target_real
                .strip_prefix(root_real)
                .map_err(|_| {
                    Error::prepare(
                        ErrorKind::Unsupported,
                        "Symlink target resolves outside archive root",
                    )
                })?
                .to_string_lossy()
                .replace('\\', "/");
            if !is_safe_relative(&rel) {
                return Err(Error::prepare(
                    ErrorKind::Unsupported,
                    "Unsafe symlink target inside archive",
                ));
            }
            files_map.insert(name, json!({ "link": rel }));
        } else if meta.is_dir() {
            let child = pack_dir_recursive(root_real, &full, payload_out, next_offset)?;
            files_map.insert(name, child);
        } else if meta.is_file() {
            let size = meta.len();
            let mut src = File::open(&full)?;
            let integrity =
                stream_copy_with_integrity(&mut src, payload_out, size, DEFAULT_BLOCK_SIZE)?;
            let mut node = Map::new();
            node.insert("size".into(), json!(size));
            node.insert("offset".into(), Value::String(next_offset.to_string()));
            if is_executable_meta(&meta) {
                node.insert("executable".into(), Value::Bool(true));
            }
            node.insert("integrity".into(), integrity);
            *next_offset = next_offset
                .checked_add(size)
                .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR offset overflow"))?;
            files_map.insert(name, Value::Object(node));
        }
    }
    Ok(json!({ "files": files_map }))
}

/// Pack a directory into an ASAR archive with 4 MiB SHA-256 block integrity.
/// Returns the SHA-256 hex digest of the header JSON string.
pub fn create_package(src_dir: &Path, destination: &Path) -> Result<String> {
    let root_real = normalize_canonical_path(src_dir)?;
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    let payload_tmp = destination.with_extension("asar.payload.tmp");
    let mut payload_file = File::create(&payload_tmp)?;
    let mut next_offset = 0u64;
    let pack_res = pack_dir_recursive(&root_real, &root_real, &mut payload_file, &mut next_offset);
    if let Err(err) = pack_res {
        let _ = fs::remove_file(&payload_tmp);
        return Err(err);
    }
    let header = pack_res?;
    payload_file.flush()?;
    drop(payload_file);

    let header_json = serde_json::to_string(&header)
        .map_err(|e| Error::prepare(ErrorKind::InvalidInput, e.to_string()).caused_by(e))?;
    let header_bytes = encode_pickle_header(&header_json);
    let mut out = File::create(destination)?;
    out.write_all(&header_bytes)?;
    let mut payload_in = File::open(&payload_tmp)?;
    io::copy(&mut payload_in, &mut out)?;
    out.sync_all()?;
    let _ = fs::remove_file(&payload_tmp);
    Ok(sha256_hex(header_json.as_bytes()))
}
