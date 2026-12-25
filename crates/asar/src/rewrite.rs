use crate::{
    format::{encode_pickle_header, is_safe_relative, read_header},
    integrity::{
        DEFAULT_BLOCK_SIZE, file_integrity, hash_file_stream, sha256_hex,
        stream_copy_with_integrity,
    },
    tree::{ensure_parent_files_mut, verify_preserved_flags, verify_replacements},
    unpacked::copy_unpacked_if_present,
};
use injectra_core::{Error, ErrorKind, Result};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsarRewriteMode {
    /// Full streaming rebuild (used on macOS `.app` archives).
    FullRebuild,
    /// Payload-preserving append rewrite (used on Windows archives with opaque/virtual entries).
    AppendPreserving,
}

/// Unified Template Method for rewriting an ASAR archive in either full-rebuild or append-preserving mode.
pub fn rewrite(
    mode: AsarRewriteMode,
    source: &Path,
    destination: &Path,
    replacements: &BTreeMap<String, Vec<u8>>,
) -> Result<String> {
    match mode {
        AsarRewriteMode::FullRebuild => rebuild(source, destination, replacements),
        AsarRewriteMode::AppendPreserving => append_rewrite(source, destination, replacements),
    }
}

struct RebuildCtx<'a> {
    src_file: File,
    src_payload_start: u64,
    src_unpacked: PathBuf,
    dst_unpacked: PathBuf,
    payload_out: File,
    next_offset: u64,
    replacements: &'a BTreeMap<String, Vec<u8>>,
    consumed: BTreeSet<String>,
}

fn rebuild_node(prefix: &str, node: &Value, ctx: &mut RebuildCtx<'_>) -> Result<Value> {
    let Some(obj) = node.as_object() else {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "Invalid ASAR header node",
        ));
    };
    if let Some(files) = obj.get("files").and_then(Value::as_object) {
        let mut next_files = Map::new();
        for (name, child) in files {
            let rel = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            if !is_safe_relative(&rel) {
                return Err(Error::prepare(
                    ErrorKind::Unsupported,
                    format!("Unsupported: unsafe archive path: {rel}"),
                ));
            }
            next_files.insert(name.clone(), rebuild_node(&rel, child, ctx)?);
        }
        let mut out = Map::new();
        out.insert("files".into(), Value::Object(next_files));
        if obj.get("unpacked").and_then(Value::as_bool) == Some(true) {
            out.insert("unpacked".into(), Value::Bool(true));
        }
        return Ok(Value::Object(out));
    }

    if let Some(link) = obj.get("link").and_then(Value::as_str) {
        if !is_safe_relative(link) {
            return Err(Error::prepare(
                ErrorKind::Unsupported,
                format!("Unsupported: unsafe archive symlink: {link}"),
            ));
        }
        let mut out = Map::new();
        out.insert("link".into(), Value::String(link.to_owned()));
        if obj.get("unpacked").and_then(Value::as_bool) == Some(true) {
            out.insert("unpacked".into(), Value::Bool(true));
        }
        return Ok(Value::Object(out));
    }

    let is_unpacked = obj.get("unpacked").and_then(Value::as_bool) == Some(true);
    let is_exec = obj.get("executable").and_then(Value::as_bool) == Some(true);
    let block_size = obj
        .get("integrity")
        .and_then(|v| v.get("blockSize"))
        .and_then(Value::as_u64)
        .map(|n| n as usize)
        .unwrap_or(DEFAULT_BLOCK_SIZE);
    if block_size == 0 {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "Invalid ASAR integrity block size",
        ));
    }

    let mut out = Map::new();
    if is_exec {
        out.insert("executable".into(), Value::Bool(true));
    }
    if is_unpacked {
        out.insert("unpacked".into(), Value::Bool(true));
        let dst_path = ctx.dst_unpacked.join(prefix);
        if let Some(bytes) = ctx.replacements.get(prefix) {
            ctx.consumed.insert(prefix.to_owned());
            if let Some(parent) = dst_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&dst_path, bytes)?;
            out.insert("size".into(), json!(bytes.len()));
            out.insert("integrity".into(), file_integrity(bytes, block_size));
        } else {
            let src_path = ctx.src_unpacked.join(prefix);
            let (size, integrity) = hash_file_stream(&src_path, block_size)?;
            out.insert("size".into(), json!(size));
            out.insert("integrity".into(), integrity);
        }
        return Ok(Value::Object(out));
    }

    if let Some(bytes) = ctx.replacements.get(prefix) {
        ctx.consumed.insert(prefix.to_owned());
        ctx.payload_out.write_all(bytes)?;
        out.insert("size".into(), json!(bytes.len()));
        out.insert("offset".into(), Value::String(ctx.next_offset.to_string()));
        out.insert("integrity".into(), file_integrity(bytes, block_size));
        ctx.next_offset = ctx
            .next_offset
            .checked_add(bytes.len() as u64)
            .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR offset overflow"))?;
        return Ok(Value::Object(out));
    }

    let size = obj
        .get("size")
        .and_then(Value::as_u64)
        .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "Invalid ASAR entry size"))?;
    let offset: u64 = obj
        .get("offset")
        .and_then(Value::as_str)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "Invalid ASAR entry offset"))?;
    let data_start = ctx
        .src_payload_start
        .checked_add(offset)
        .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR offset overflow"))?;
    ctx.src_file.seek(SeekFrom::Start(data_start))?;
    let integrity =
        stream_copy_with_integrity(&mut ctx.src_file, &mut ctx.payload_out, size, block_size)?;
    out.insert("size".into(), json!(size));
    out.insert("offset".into(), Value::String(ctx.next_offset.to_string()));
    out.insert("integrity".into(), integrity);
    ctx.next_offset = ctx
        .next_offset
        .checked_add(size)
        .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR offset overflow"))?;
    Ok(Value::Object(out))
}

/// Full streaming ASAR rebuilder (used on macOS `.app` archives).
pub fn rebuild(
    source: &Path,
    destination: &Path,
    replacements: &BTreeMap<String, Vec<u8>>,
) -> Result<String> {
    let raw = read_header(source)?;
    let src_payload_start = 8u64
        .checked_add(raw.header_size)
        .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR header overflow"))?;
    let (src_unpacked, dst_unpacked) = copy_unpacked_if_present(source, destination)?;

    let payload_tmp = destination.with_extension("asar.payload.tmp");
    let mut ctx = RebuildCtx {
        src_file: File::open(source)?,
        src_payload_start,
        src_unpacked,
        dst_unpacked,
        payload_out: File::create(&payload_tmp)?,
        next_offset: 0,
        replacements,
        consumed: BTreeSet::new(),
    };

    let mut next_header = match rebuild_node("", &raw.header, &mut ctx) {
        Ok(h) => h,
        Err(err) => {
            drop(ctx);
            let _ = fs::remove_file(&payload_tmp);
            return Err(err);
        }
    };

    for (name, bytes) in replacements {
        if ctx.consumed.contains(name) {
            continue;
        }
        let (files_obj, leaf) = match ensure_parent_files_mut(&mut next_header, name) {
            Ok(pair) => pair,
            Err(err) => {
                drop(ctx);
                let _ = fs::remove_file(&payload_tmp);
                return Err(err);
            }
        };
        ctx.payload_out.write_all(bytes)?;
        let node = json!({
            "size": bytes.len(),
            "offset": ctx.next_offset.to_string(),
            "integrity": file_integrity(bytes, DEFAULT_BLOCK_SIZE),
        });
        ctx.next_offset = ctx
            .next_offset
            .checked_add(bytes.len() as u64)
            .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR offset overflow"))?;
        files_obj.insert(leaf.to_owned(), node);
    }

    ctx.payload_out.flush()?;
    drop(ctx);

    let next_header_json = serde_json::to_string(&next_header)
        .map_err(|e| Error::prepare(ErrorKind::InvalidInput, e.to_string()).caused_by(e))?;
    let header_bytes = encode_pickle_header(&next_header_json);
    let mut out = File::create(destination)?;
    out.write_all(&header_bytes)?;
    let mut payload_in = File::open(&payload_tmp)?;
    io::copy(&mut payload_in, &mut out)?;
    out.sync_all()?;
    let _ = fs::remove_file(&payload_tmp);

    let verified = read_header(destination)?;
    verify_preserved_flags("", &raw.header, &verified.header)?;
    verify_replacements(destination, replacements, "Rebuilt")?;
    Ok(sha256_hex(next_header_json.as_bytes()))
}

fn validate_header_tree(prefix: &str, node: &Value) -> Result<()> {
    let Some(obj) = node.as_object() else {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "Invalid ASAR header node",
        ));
    };
    if let Some(files) = obj.get("files").and_then(Value::as_object) {
        for (name, child) in files {
            let rel = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            if !is_safe_relative(&rel) {
                return Err(Error::prepare(
                    ErrorKind::Unsupported,
                    format!("Unsupported: unsafe archive path: {rel}"),
                ));
            }
            validate_header_tree(&rel, child)?;
        }
        return Ok(());
    }
    if let Some(link) = obj.get("link").and_then(Value::as_str)
        && !is_safe_relative(link)
    {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            format!("Unsupported: unsafe archive symlink: {link}"),
        ));
    }
    Ok(())
}

/// Payload-preserving ASAR append rewriter (preserves untouched bytes, opaque metadata,
/// and missing untouched unpacked entries while validating all header paths and symlinks).
pub fn append_rewrite(
    source: &Path,
    destination: &Path,
    replacements: &BTreeMap<String, Vec<u8>>,
) -> Result<String> {
    let raw = read_header(source)?;
    validate_header_tree("", &raw.header)?;
    let source_len = fs::metadata(source)?.len();
    let payload_start = 8u64
        .checked_add(raw.header_size)
        .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR header overflow"))?;
    if source_len < payload_start {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "Invalid ASAR payload boundary",
        ));
    }
    let mut header = raw.header;
    let mut next_offset = source_len - payload_start;
    let mut appended: Vec<&[u8]> = Vec::new();
    let (_src_unpacked, dst_unpacked) = copy_unpacked_if_present(source, destination)?;

    for (name, bytes) in replacements {
        let (files_obj, leaf) = ensure_parent_files_mut(&mut header, name)?;
        let mut node_obj = match files_obj.get(leaf) {
            Some(existing) => {
                if existing.get("files").is_some() || existing.get("link").is_some() {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        "Replacement target is not a regular file",
                    ));
                }
                existing.as_object().cloned().unwrap_or_default()
            }
            None => Map::new(),
        };

        let block_size = node_obj
            .get("integrity")
            .and_then(|v| v.get("blockSize"))
            .and_then(Value::as_u64)
            .map(|n| n as usize)
            .unwrap_or(DEFAULT_BLOCK_SIZE);
        if block_size == 0 {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "Invalid ASAR integrity block size",
            ));
        }
        node_obj.insert("size".into(), json!(bytes.len()));
        node_obj.insert("integrity".into(), file_integrity(bytes, block_size));

        if node_obj.get("unpacked").and_then(Value::as_bool) == Some(true) {
            let out_path = dst_unpacked.join(name);
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(out_path, bytes)?;
        } else {
            node_obj.insert("offset".into(), Value::String(next_offset.to_string()));
            next_offset = next_offset
                .checked_add(bytes.len() as u64)
                .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR offset overflow"))?;
            appended.push(bytes.as_slice());
        }
        files_obj.insert(leaf.to_owned(), Value::Object(node_obj));
    }

    let next_header_json = serde_json::to_string(&header)
        .map_err(|e| Error::prepare(ErrorKind::InvalidInput, e.to_string()).caused_by(e))?;
    let header_bytes = encode_pickle_header(&next_header_json);

    let mut out = File::create(destination)?;
    out.write_all(&header_bytes)?;
    let mut src_file = File::open(source)?;
    src_file.seek(SeekFrom::Start(payload_start))?;
    io::copy(&mut src_file, &mut out)?;
    for chunk in appended {
        out.write_all(chunk)?;
    }
    out.sync_all()?;

    verify_replacements(destination, replacements, "Appended")?;
    Ok(sha256_hex(next_header_json.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use crate::stat_entry;
    use crate::{create_package, extract_file, format::unpacked_dir, read_header};
    use uuid::Uuid;

    fn write_synthetic_asar(path: &Path, header: &Value, payload: &[u8]) {
        let json_str = serde_json::to_string(header).unwrap();
        let mut out = encode_pickle_header(&json_str);
        out.extend_from_slice(payload);
        fs::write(path, out).unwrap();
    }

    #[test]
    fn append_rewrite_preserves_original_payload_opaque_records_and_updates_integrity() {
        let tmp = std::env::temp_dir().join(format!("injectra-rust-asar-{}", Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let src = tmp.join("before.asar");
        let dst = tmp.join("after.asar");
        let header = json!({
            "files": {
                "main.js": { "size": 3, "offset": "0" },
                "virtual": { "size": -1000, "offset": "0" },
                "missing": { "size": 10, "unpacked": true }
            }
        });
        write_synthetic_asar(&src, &header, b"abc");

        let mut replacements = BTreeMap::new();
        replacements.insert("main.js".into(), b"updated".to_vec());
        replacements.insert(".injectra/bootstrap.cjs".into(), b"owned".to_vec());

        let digest = rewrite(AsarRewriteMode::AppendPreserving, &src, &dst, &replacements).unwrap();
        let after = read_header(&dst).unwrap();
        assert_eq!(digest, sha256_hex(after.header_json.as_bytes()));
        assert_eq!(after.header["files"]["virtual"], header["files"]["virtual"]);
        assert_eq!(after.header["files"]["missing"], header["files"]["missing"]);
        assert_eq!(extract_file(&dst, "main.js").unwrap(), b"updated");
        assert_eq!(
            extract_file(&dst, ".injectra/bootstrap.cjs").unwrap(),
            b"owned"
        );
        assert_eq!(extract_file(&src, "main.js").unwrap(), b"abc");

        let dst_bytes = fs::read(&dst).unwrap();
        let start = 8 + after.header_size as usize;
        assert_eq!(&dst_bytes[start..start + 3], b"abc");

        // Unsafe entry paths and escaping symlinks in source header must be rejected.
        let bad_link = tmp.join("bad-link.asar");
        write_synthetic_asar(
            &bad_link,
            &json!({"files": {"escape": {"link": "../outside"}}}),
            b"",
        );
        assert_eq!(
            append_rewrite(&bad_link, &tmp.join("bad-link-out.asar"), &replacements)
                .unwrap_err()
                .kind,
            ErrorKind::Unsupported
        );
        let bad_name = tmp.join("bad-name.asar");
        write_synthetic_asar(
            &bad_name,
            &json!({"files": {"..": {"size": 0, "offset": "0"}}}),
            b"",
        );
        assert_eq!(
            append_rewrite(&bad_name, &tmp.join("bad-name-out.asar"), &replacements)
                .unwrap_err()
                .kind,
            ErrorKind::Unsupported
        );

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn create_package_and_rebuild_preserve_symlinks_executable_unpacked_and_zero_byte_integrity() {
        let tmp = std::env::temp_dir().join(format!("injectra-rust-rebuild-{}", Uuid::new_v4()));
        let src_dir = tmp.join("src");
        fs::create_dir_all(src_dir.join("bin")).unwrap();
        fs::write(src_dir.join("main.js"), b"console.log('orig');").unwrap();
        fs::write(src_dir.join("empty.txt"), b"").unwrap();
        let tool = src_dir.join("bin/tool.sh");
        fs::write(&tool, b"#!/bin/sh\necho ok\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
            std::os::unix::fs::symlink("../main.js", src_dir.join("bin/link.js")).unwrap();
        }

        let packed = tmp.join("orig.asar");
        let pack_digest = create_package(&src_dir, &packed).unwrap();
        let raw = read_header(&packed).unwrap();
        assert_eq!(pack_digest, sha256_hex(raw.header_json.as_bytes()));
        assert_eq!(
            raw.header["files"]["empty.txt"]["integrity"]["blocks"],
            json!([sha256_hex(b"")])
        );
        #[cfg(unix)]
        {
            assert_eq!(
                stat_entry(&packed, "bin/tool.sh").unwrap().unwrap()["executable"],
                json!(true)
            );
            assert_eq!(
                stat_entry(&packed, "bin/link.js").unwrap().unwrap()["link"],
                json!("main.js")
            );
        }

        let unpacked_src = tmp.join("with_unpacked.asar");
        fs::create_dir_all(unpacked_dir(&unpacked_src).join("native")).unwrap();
        fs::write(
            unpacked_dir(&unpacked_src).join("native/addon.bin"),
            b"native-bytes",
        )
        .unwrap();
        let mut header_with_unpacked = raw.header.clone();
        header_with_unpacked["files"]["native"] = json!({
            "unpacked": true,
            "files": {
                "addon.bin": { "size": 12, "unpacked": true }
            }
        });
        let orig_bytes = fs::read(&packed).unwrap();
        let orig_payload = &orig_bytes[(8 + raw.header_size as usize)..];
        write_synthetic_asar(&unpacked_src, &header_with_unpacked, orig_payload);

        let rebuilt = tmp.join("rebuilt.asar");
        let mut replacements = BTreeMap::new();
        replacements.insert("main.js".into(), b"console.log('patched');".to_vec());
        replacements.insert(".injectra/bootstrap.cjs".into(), b"boot".to_vec());

        let rebuilt_digest = rewrite(
            AsarRewriteMode::FullRebuild,
            &unpacked_src,
            &rebuilt,
            &replacements,
        )
        .unwrap();
        let rebuilt_raw = read_header(&rebuilt).unwrap();
        assert_eq!(
            rebuilt_digest,
            sha256_hex(rebuilt_raw.header_json.as_bytes())
        );
        assert_eq!(
            extract_file(&rebuilt, "main.js").unwrap(),
            b"console.log('patched');"
        );
        assert_eq!(extract_file(&rebuilt, "empty.txt").unwrap(), b"");
        assert_eq!(
            extract_file(&rebuilt, ".injectra/bootstrap.cjs").unwrap(),
            b"boot"
        );
        assert_eq!(
            extract_file(&rebuilt, "native/addon.bin").unwrap(),
            b"native-bytes"
        );
        #[cfg(unix)]
        {
            assert_eq!(
                stat_entry(&rebuilt, "bin/tool.sh").unwrap().unwrap()["executable"],
                json!(true)
            );
            assert_eq!(
                stat_entry(&rebuilt, "bin/link.js").unwrap().unwrap()["link"],
                json!("main.js")
            );
        }

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn rebuild_rejects_unsafe_paths_and_escaping_symlinks() {
        let tmp = std::env::temp_dir().join(format!("injectra-rust-unsafe-{}", Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let bad_asar = tmp.join("bad.asar");
        write_synthetic_asar(
            &bad_asar,
            &json!({ "files": { "escape": { "link": "../outside" } } }),
            b"",
        );
        let err = rebuild(&bad_asar, &tmp.join("out.asar"), &BTreeMap::new()).unwrap_err();
        assert_eq!(err.kind, ErrorKind::Unsupported);
        let _ = fs::remove_dir_all(&tmp);
    }
}
