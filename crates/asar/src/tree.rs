use crate::{format::is_safe_relative, integrity::sha256_hex};
use injectra_core::{Error, ErrorKind, Result};
use serde_json::{Map, Value, json};
use std::{collections::BTreeMap, path::Path};

/// Walk or create intermediate directory nodes for `rel_path` and return the parent `files` map + leaf name.
pub(crate) fn ensure_parent_files_mut<'a>(
    header: &'a mut Value,
    rel_path: &'a str,
) -> Result<(&'a mut Map<String, Value>, &'a str)> {
    if !is_safe_relative(rel_path) {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            format!("Unsafe replacement path: {rel_path}"),
        ));
    }
    let parts: Vec<&str> = rel_path.split('/').collect();
    let mut cursor = header;
    for dir_part in &parts[..parts.len() - 1] {
        let files_obj = cursor
            .as_object_mut()
            .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "Invalid ASAR directory node"))?
            .entry("files")
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .ok_or_else(|| {
                Error::prepare(ErrorKind::InvalidInput, "ASAR files field is not an object")
            })?;
        cursor = files_obj
            .entry((*dir_part).to_owned())
            .or_insert_with(|| json!({ "files": {} }));
        if cursor.get("files").is_none() || cursor.get("link").is_some() {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "Replacement parent is not a directory",
            ));
        }
    }
    let files_obj = cursor
        .as_object_mut()
        .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "Invalid ASAR directory node"))?
        .entry("files")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| {
            Error::prepare(ErrorKind::InvalidInput, "ASAR files field is not an object")
        })?;
    Ok((files_obj, *parts.last().unwrap()))
}

pub(crate) fn verify_preserved_flags(prefix: &str, orig: &Value, rebuilt: &Value) -> Result<()> {
    let Some(orig_obj) = orig.as_object() else {
        return Ok(());
    };
    let Some(rebuilt_obj) = rebuilt.as_object() else {
        return Err(Error::prepare(
            ErrorKind::Io,
            format!("Rebuilt ASAR node missing: {prefix}"),
        ));
    };
    for flag in ["unpacked", "link", "executable"] {
        if orig_obj.get(flag) != rebuilt_obj.get(flag) {
            return Err(Error::prepare(
                ErrorKind::Io,
                format!("Archive state changed: {prefix}: {flag}"),
            ));
        }
    }
    if let Some(orig_files) = orig_obj.get("files").and_then(Value::as_object) {
        let Some(rebuilt_files) = rebuilt_obj.get("files").and_then(Value::as_object) else {
            return Err(Error::prepare(
                ErrorKind::Io,
                format!("Archive directory lost: {prefix}"),
            ));
        };
        for (name, child) in orig_files {
            let rel = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            let got = rebuilt_files.get(name).ok_or_else(|| {
                Error::prepare(ErrorKind::Io, format!("Archive entry missing: {rel}"))
            })?;
            verify_preserved_flags(&rel, child, got)?;
        }
    }
    Ok(())
}

pub(crate) fn verify_replacements(
    destination: &Path,
    replacements: &BTreeMap<String, Vec<u8>>,
    label: &str,
) -> Result<()> {
    let archive = crate::format::AsarArchive::open(destination)?;
    for (name, expected) in replacements {
        let actual = archive.extract_file(name)?;
        if sha256_hex(&actual) != sha256_hex(expected) {
            return Err(Error::prepare(
                ErrorKind::Io,
                format!("{label} ASAR verification mismatch: {name}"),
            ));
        }
    }
    Ok(())
}
