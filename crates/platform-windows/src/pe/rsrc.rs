use super::{PeIntegrityRecord, SectionHeader, rva_to_file_offset, u16_le, u32_le};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
};

const MAX_RSRC_BYTES: usize = 16 * 1024 * 1024;
const MAX_INTEGRITY_JSON_BYTES: usize = 1024 * 1024;

fn read_utf16_dir_name(rsrc: &[u8], offset: usize) -> Option<String> {
    let char_len = usize::from(u16_le(rsrc, offset)?);
    if char_len == 0 || char_len > 256 {
        return None;
    }
    let start = offset.checked_add(2)?;
    let byte_len = char_len.checked_mul(2)?;
    let slice = rsrc.get(start..start.checked_add(byte_len)?)?;
    let units: Vec<u16> = slice
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16(&units).ok()
}

fn find_named_subdir(rsrc: &[u8], dir_off: usize, expected_upper: &str) -> Option<usize> {
    let named_count = usize::from(u16_le(rsrc, dir_off.checked_add(12)?)?);
    let entries_start = dir_off.checked_add(16)?;
    for idx in 0..named_count {
        let entry_off = entries_start.checked_add(idx.checked_mul(8)?)?;
        let name_field = u32_le(rsrc, entry_off)?;
        let data_field = u32_le(rsrc, entry_off + 4)?;
        if (name_field & 0x8000_0000) == 0 || (data_field & 0x8000_0000) == 0 {
            continue;
        }
        let name_off = (name_field & 0x7fff_ffff) as usize;
        if let Some(name) = read_utf16_dir_name(rsrc, name_off)
            && name.eq_ignore_ascii_case(expected_upper)
        {
            return Some((data_field & 0x7fff_ffff) as usize);
        }
    }
    None
}

fn find_first_leaf_data_entry(rsrc: &[u8], dir_off: usize) -> Option<(u32, u32)> {
    let named_count = usize::from(u16_le(rsrc, dir_off.checked_add(12)?)?);
    let id_count = usize::from(u16_le(rsrc, dir_off.checked_add(14)?)?);
    let total = named_count.checked_add(id_count)?;
    let entries_start = dir_off.checked_add(16)?;
    for idx in 0..total {
        let entry_off = entries_start.checked_add(idx.checked_mul(8)?)?;
        let data_field = u32_le(rsrc, entry_off + 4)?;
        if (data_field & 0x8000_0000) != 0 {
            continue;
        }
        let leaf_off = data_field as usize;
        let data_rva = u32_le(rsrc, leaf_off)?;
        let data_size = u32_le(rsrc, leaf_off.checked_add(4)?)?;
        return Some((data_rva, data_size));
    }
    None
}

fn parse_integrity_json(bytes: &[u8]) -> Vec<PeIntegrityRecord> {
    let trimmed = match bytes.iter().rposition(|&b| b != 0) {
        Some(last) => &bytes[..=last],
        None => return Vec::new(),
    };
    serde_json::from_slice::<Vec<PeIntegrityRecord>>(trimmed).unwrap_or_default()
}

pub(super) fn parse_asar_integrity(
    file: &mut File,
    sections: &[SectionHeader],
    rsrc_rva: u32,
    rsrc_size: usize,
) -> Vec<PeIntegrityRecord> {
    if rsrc_rva == 0 || rsrc_size == 0 || rsrc_size > MAX_RSRC_BYTES {
        return Vec::new();
    }
    let Some((rsrc_file_off, avail)) = rva_to_file_offset(sections, rsrc_rva) else {
        return Vec::new();
    };
    let read_len = rsrc_size.min(avail);
    let mut rsrc = vec![0u8; read_len];
    if file.seek(SeekFrom::Start(rsrc_file_off)).is_err() || file.read_exact(&mut rsrc).is_err() {
        return Vec::new();
    }

    (|| -> Option<Vec<PeIntegrityRecord>> {
        let type_dir = find_named_subdir(&rsrc, 0, "INTEGRITY")?;
        let name_dir = find_named_subdir(&rsrc, type_dir, "ELECTRONASAR")?;
        let (data_rva, data_size) = find_first_leaf_data_entry(&rsrc, name_dir)?;
        let data_size = data_size as usize;
        if data_size == 0 || data_size > MAX_INTEGRITY_JSON_BYTES {
            return None;
        }
        let (data_file_off, data_avail) = rva_to_file_offset(sections, data_rva)?;
        if data_size > data_avail {
            return None;
        }
        let mut payload = vec![0u8; data_size];
        file.seek(SeekFrom::Start(data_file_off)).ok()?;
        file.read_exact(&mut payload).ok()?;
        Some(parse_integrity_json(&payload))
    })()
    .unwrap_or_default()
}
