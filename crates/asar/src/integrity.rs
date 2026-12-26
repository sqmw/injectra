use injectra_core::{Error, ErrorKind, Result};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fmt::Write as _,
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
};

pub const DEFAULT_BLOCK_SIZE: usize = 4 * 1024 * 1024;

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex_lower(&Sha256::digest(bytes))
}

pub fn file_integrity(bytes: &[u8], block_size: usize) -> Value {
    let mut blocks = Vec::new();
    let mut offset = 0usize;
    while offset + block_size <= bytes.len() {
        blocks.push(Value::String(sha256_hex(
            &bytes[offset..offset + block_size],
        )));
        offset += block_size;
    }
    blocks.push(Value::String(sha256_hex(&bytes[offset..])));
    json!({
        "algorithm": "SHA256",
        "hash": sha256_hex(bytes),
        "blockSize": block_size,
        "blocks": blocks,
    })
}

pub(crate) fn stream_copy_with_integrity<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    expected_len: u64,
    block_size: usize,
) -> Result<Value> {
    let mut file_hasher = Sha256::new();
    let mut block_hasher = Sha256::new();
    let mut blocks = Vec::new();
    let mut block_filled = 0usize;
    let mut remaining = expected_len;
    let mut buf = vec![0u8; 64 * 1024];
    while remaining > 0 {
        let want = (remaining as usize).min(buf.len());
        let n = reader.read(&mut buf[..want])?;
        if n == 0 {
            return Err(Error::prepare(
                ErrorKind::Io,
                "Unexpected EOF while streaming ASAR payload",
            ));
        }
        writer.write_all(&buf[..n])?;
        file_hasher.update(&buf[..n]);
        let mut slice = &buf[..n];
        while !slice.is_empty() {
            let take = (block_size - block_filled).min(slice.len());
            block_hasher.update(&slice[..take]);
            block_filled += take;
            slice = &slice[take..];
            if block_filled == block_size {
                let done = std::mem::take(&mut block_hasher);
                blocks.push(Value::String(hex_lower(&done.finalize())));
                block_filled = 0;
            }
        }
        remaining -= n as u64;
    }
    blocks.push(Value::String(hex_lower(&block_hasher.finalize())));
    Ok(json!({
        "algorithm": "SHA256",
        "hash": hex_lower(&file_hasher.finalize()),
        "blockSize": block_size,
        "blocks": blocks,
    }))
}

pub(crate) fn hash_file_stream(path: &Path, block_size: usize) -> Result<(u64, Value)> {
    let meta = fs::metadata(path)?;
    let size = meta.len();
    let mut file = File::open(path)?;
    let mut sink = io::sink();
    let integrity = stream_copy_with_integrity(&mut file, &mut sink, size, block_size)?;
    Ok((size, integrity))
}
