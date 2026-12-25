use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_common::{normalize_canonical_path, path_starts_with};
use serde_json::Value;
use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

pub(crate) const MAX_HEADER_BYTES: usize = 16 * 1024 * 1024;
pub(crate) const MAX_ENTRY_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct RawHeader {
    pub header_size: u64,
    pub header_json: String,
    pub header: Value,
}

/// Opened ASAR archive with its parsed header cached for repeated entry reads.
#[derive(Debug, Clone)]
pub struct AsarArchive {
    path: PathBuf,
    raw: RawHeader,
    data_offset: u64,
}

pub fn is_safe_relative(rel: &str) -> bool {
    !rel.is_empty()
        && !rel.starts_with('/')
        && !rel.contains('\\')
        && !rel.contains('\0')
        && rel
            .split('/')
            .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

pub fn unpacked_dir(asar_path: &Path) -> PathBuf {
    let mut name = asar_path.as_os_str().to_os_string();
    name.push(".unpacked");
    PathBuf::from(name)
}

pub fn encode_pickle_header(header_json: &str) -> Vec<u8> {
    let text = header_json.as_bytes();
    let pad = (4 - (text.len() % 4)) % 4;
    let string_obj_size = (4 + text.len() + pad) as u32;
    let header_size = string_obj_size + 4;
    let mut out = Vec::with_capacity(8 + header_size as usize);
    out.extend_from_slice(&4u32.to_le_bytes());
    out.extend_from_slice(&header_size.to_le_bytes());
    out.extend_from_slice(&string_obj_size.to_le_bytes());
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text);
    out.resize(out.len() + pad, 0);
    out
}

pub fn read_header(asar_path: &Path) -> Result<RawHeader> {
    let mut file = File::open(asar_path)?;
    let mut prefix = [0u8; 16];
    file.read_exact(&mut prefix)?;
    let header_size = u64::from(u32::from_le_bytes(prefix[4..8].try_into().unwrap()));
    let json_len = u32::from_le_bytes(prefix[12..16].try_into().unwrap()) as usize;
    if json_len == 0 || json_len > MAX_HEADER_BYTES || header_size < (json_len as u64 + 8) {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            "Invalid ASAR pickle header boundary",
        ));
    }
    let mut json_bytes = vec![0u8; json_len];
    file.read_exact(&mut json_bytes)?;
    let header_json = String::from_utf8(json_bytes)
        .map_err(|e| Error::prepare(ErrorKind::InvalidInput, e.to_string()).caused_by(e))?;
    let header: Value = serde_json::from_str(&header_json)
        .map_err(|e| Error::prepare(ErrorKind::InvalidInput, e.to_string()).caused_by(e))?;
    Ok(RawHeader {
        header_size,
        header_json,
        header,
    })
}

impl AsarArchive {
    pub fn open(asar_path: &Path) -> Result<Self> {
        let raw = read_header(asar_path)?;
        let data_offset = 8u64
            .checked_add(raw.header_size)
            .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR header overflow"))?;
        Ok(Self {
            path: asar_path.to_path_buf(),
            raw,
            data_offset,
        })
    }

    pub fn raw_header(&self) -> &RawHeader {
        &self.raw
    }

    pub fn stat(&self, rel_path: &str) -> Result<Option<&Value>> {
        if !is_safe_relative(rel_path) {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "Unsafe relative ASAR entry path",
            ));
        }
        let mut node = &self.raw.header;
        for part in rel_path.split('/') {
            let Some(next) = node.get("files").and_then(|f| f.get(part)) else {
                return Ok(None);
            };
            node = next;
        }
        Ok(Some(node))
    }

    pub fn read_entry_bounded(&self, rel_path: &str, max_bytes: u64) -> Result<Vec<u8>> {
        let node = self
            .stat(rel_path)?
            .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR entry not found"))?;
        if node.get("files").is_some() || node.get("link").is_some() {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "ASAR entry is not a regular file",
            ));
        }
        let size = node
            .get("size")
            .and_then(Value::as_u64)
            .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "Invalid ASAR entry size"))?;
        if size > max_bytes {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "ASAR entry exceeds safety bound",
            ));
        }
        if node.get("unpacked").and_then(Value::as_bool) == Some(true) {
            let root = unpacked_dir(&self.path);
            let root_real = normalize_canonical_path(&root)?;
            let candidate = normalize_canonical_path(&root.join(rel_path))?;
            if !path_starts_with(&candidate, &root_real) {
                return Err(Error::prepare(
                    ErrorKind::Unsupported,
                    "Unpacked ASAR entry resolves outside unpacked directory",
                ));
            }
            let meta = fs::metadata(&candidate)?;
            if meta.len() > max_bytes {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "Unpacked ASAR entry exceeds safety bound",
                ));
            }
            return Ok(fs::read(candidate)?);
        }
        let offset: u64 = node
            .get("offset")
            .and_then(Value::as_str)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "Invalid ASAR entry offset"))?;
        let data_start = self
            .data_offset
            .checked_add(offset)
            .ok_or_else(|| Error::prepare(ErrorKind::InvalidInput, "ASAR offset overflow"))?;
        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(data_start))?;
        let mut buf = vec![0u8; size as usize];
        file.read_exact(&mut buf)?;
        Ok(buf)
    }

    pub fn extract_file(&self, rel_path: &str) -> Result<Vec<u8>> {
        self.read_entry_bounded(rel_path, MAX_ENTRY_BYTES)
    }
}

pub fn stat_entry(asar_path: &Path, rel_path: &str) -> Result<Option<Value>> {
    let archive = AsarArchive::open(asar_path)?;
    Ok(archive.stat(rel_path)?.cloned())
}

pub fn extract_file(asar_path: &Path, rel_path: &str) -> Result<Vec<u8>> {
    AsarArchive::open(asar_path)?.extract_file(rel_path)
}
