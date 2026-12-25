//! Pure-Rust read-only PE32 / PE32+ Import (`data_dir[1]`) and Delay-Import (`data_dir[13]`) DLL reader.
use super::{SectionHeader, rva_to_file_offset, u32_le};
use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Seek, SeekFrom},
};

const MAX_IMPORT_DESCRIPTORS: usize = 512;
const MAX_DLL_NAME_BYTES: usize = 256;

fn read_c_string_at_rva(file: &mut File, sections: &[SectionHeader], rva: u32) -> Option<String> {
    if rva == 0 {
        return None;
    }
    let (off, avail) = rva_to_file_offset(sections, rva)?;
    let to_read = avail.min(MAX_DLL_NAME_BYTES);
    if to_read == 0 {
        return None;
    }
    let mut buf = [0u8; MAX_DLL_NAME_BYTES];
    file.seek(SeekFrom::Start(off)).ok()?;
    file.read_exact(&mut buf[..to_read]).ok()?;
    let end = buf[..to_read]
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(to_read);
    if end == 0 {
        return None;
    }
    let raw = std::str::from_utf8(&buf[..end]).ok()?.trim();
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_graphic() || b == b' ') {
        return None;
    }
    Some(raw.to_owned())
}

fn push_unique_ci(out: &mut Vec<String>, seen: &mut HashSet<String>, name: String) {
    let key = name.to_ascii_lowercase();
    if seen.insert(key) {
        out.push(name);
    }
}

fn parse_standard_imports(
    file: &mut File,
    sections: &[SectionHeader],
    import_rva: u32,
    import_size: u32,
    out: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    if import_rva == 0 || import_size < 20 {
        return;
    }
    let Some((dir_off, dir_avail)) = rva_to_file_offset(sections, import_rva) else {
        return;
    };
    let max_by_size = (import_size as usize) / 20;
    let max_by_avail = dir_avail / 20;
    let count = max_by_size.min(max_by_avail).min(MAX_IMPORT_DESCRIPTORS);
    if count == 0 {
        return;
    }
    let mut table = vec![0u8; count * 20];
    if file.seek(SeekFrom::Start(dir_off)).is_err() || file.read_exact(&mut table).is_err() {
        return;
    }
    for chunk in table.chunks_exact(20) {
        let orig_first_thunk = u32_le(chunk, 0).unwrap_or(0);
        let name_rva = u32_le(chunk, 12).unwrap_or(0);
        let first_thunk = u32_le(chunk, 16).unwrap_or(0);
        if orig_first_thunk == 0 && name_rva == 0 && first_thunk == 0 {
            break;
        }
        if let Some(name) = read_c_string_at_rva(file, sections, name_rva) {
            push_unique_ci(out, seen, name);
        }
    }
}

fn parse_delay_imports(
    file: &mut File,
    sections: &[SectionHeader],
    delay_rva: u32,
    delay_size: u32,
    image_base: Option<u64>,
    out: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    if delay_rva == 0 || delay_size < 32 {
        return;
    }
    let Some((dir_off, dir_avail)) = rva_to_file_offset(sections, delay_rva) else {
        return;
    };
    let max_by_size = (delay_size as usize) / 32;
    let max_by_avail = dir_avail / 32;
    let count = max_by_size.min(max_by_avail).min(MAX_IMPORT_DESCRIPTORS);
    if count == 0 {
        return;
    }
    let mut table = vec![0u8; count * 32];
    if file.seek(SeekFrom::Start(dir_off)).is_err() || file.read_exact(&mut table).is_err() {
        return;
    }
    for chunk in table.chunks_exact(32) {
        let attrs = u32_le(chunk, 0).unwrap_or(0);
        let raw_name = u32_le(chunk, 4).unwrap_or(0);
        if raw_name == 0 {
            break;
        }
        let name_rva = if (attrs & 1) != 0 {
            Some(raw_name)
        } else {
            image_base
                .and_then(|base| u64::from(raw_name).checked_sub(base))
                .and_then(|rva| u32::try_from(rva).ok())
        };
        if let Some(rva) = name_rva
            && let Some(name) = read_c_string_at_rva(file, sections, rva)
        {
            push_unique_ci(out, seen, name);
        }
    }
}

pub(super) fn parse_imported_dlls(
    file: &mut File,
    sections: &[SectionHeader],
    import_rva: u32,
    import_size: u32,
    delay_rva: u32,
    delay_size: u32,
    image_base: Option<u64>,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    parse_standard_imports(file, sections, import_rva, import_size, &mut out, &mut seen);
    parse_delay_imports(
        file, sections, delay_rva, delay_size, image_base, &mut out, &mut seen,
    );
    out
}
