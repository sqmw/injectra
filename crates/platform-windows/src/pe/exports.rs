use super::{SectionHeader, rva_to_file_offset, u32_le};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
};

const MAX_EXPORT_NAMES: usize = 131_072;
const MAX_EXPORT_STRTAB_BYTES: usize = 32 * 1024 * 1024;

const MSVC_V8_GET_CURRENT: &[u8] = b"?GetCurrent@Isolate@v8@@";
const MSVC_V8_HANDLE_SCOPE: &[u8] = b"??0HandleScope@v8@@";
const MSVC_V8_COMPILE_SCRIPT: &[u8] = b"?Compile@Script@v8@@";

pub(super) fn parse_exports_msvc_v8(
    file: &mut File,
    sections: &[SectionHeader],
    export_rva: u32,
    export_size: u32,
) -> bool {
    if export_rva == 0 || export_size < 40 {
        return false;
    }
    let Some((edir_off, edir_avail)) = rva_to_file_offset(sections, export_rva) else {
        return false;
    };
    if edir_avail < 40 {
        return false;
    }
    let mut edir = [0u8; 40];
    if file.seek(SeekFrom::Start(edir_off)).is_err() || file.read_exact(&mut edir).is_err() {
        return false;
    }
    let Some(raw_num_names) = u32_le(&edir, 24) else {
        return false;
    };
    let Some(names_rva) = u32_le(&edir, 32) else {
        return false;
    };
    let num_names = (raw_num_names as usize).min(MAX_EXPORT_NAMES);
    if num_names == 0 || names_rva == 0 {
        return false;
    }
    let Some((names_off, names_avail)) = rva_to_file_offset(sections, names_rva) else {
        return false;
    };
    let table_count = num_names.min(names_avail / 4);
    if table_count == 0 {
        return false;
    }
    let mut name_rvas_buf = vec![0u8; table_count * 4];
    if file.seek(SeekFrom::Start(names_off)).is_err()
        || file.read_exact(&mut name_rvas_buf).is_err()
    {
        return false;
    }

    let mut min_rva = u32::MAX;
    let mut max_rva = 0u32;
    let mut name_rvas = Vec::with_capacity(table_count);
    for chunk in name_rvas_buf.chunks_exact(4) {
        let rva = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        if rva != 0 {
            min_rva = min_rva.min(rva);
            max_rva = max_rva.max(rva);
            name_rvas.push(rva);
        }
    }
    if name_rvas.is_empty() {
        return false;
    }

    let mut seen_get_current = false;
    let mut seen_handle_scope = false;
    let mut seen_compile = false;
    let check_name = |name: &[u8], s0: &mut bool, s1: &mut bool, s2: &mut bool| -> bool {
        if !*s0 && name.starts_with(MSVC_V8_GET_CURRENT) {
            *s0 = true;
        }
        if !*s1 && name.starts_with(MSVC_V8_HANDLE_SCOPE) {
            *s1 = true;
        }
        if !*s2 && name.starts_with(MSVC_V8_COMPILE_SCRIPT) {
            *s2 = true;
        }
        *s0 && *s1 && *s2
    };

    if let Some((min_off, min_avail)) = rva_to_file_offset(sections, min_rva)
        && let Some(span_needed) = max_rva
            .checked_sub(min_rva)
            .and_then(|d| (d as usize).checked_add(256))
    {
        let read_len = span_needed.min(min_avail).min(MAX_EXPORT_STRTAB_BYTES);
        if span_needed <= MAX_EXPORT_STRTAB_BYTES && read_len > 0 {
            let mut strtab = vec![0u8; read_len];
            if file.seek(SeekFrom::Start(min_off)).is_ok() && file.read_exact(&mut strtab).is_ok() {
                for &rva in &name_rvas {
                    let rel = (rva - min_rva) as usize;
                    if rel < strtab.len() {
                        let tail = &strtab[rel..];
                        let end = tail.iter().position(|&b| b == 0).unwrap_or(tail.len());
                        if check_name(
                            &tail[..end],
                            &mut seen_get_current,
                            &mut seen_handle_scope,
                            &mut seen_compile,
                        ) {
                            return true;
                        }
                    }
                }
                return false;
            }
        }
    }

    let mut scratch = [0u8; 128];
    for rva in name_rvas {
        let Some((off, avail)) = rva_to_file_offset(sections, rva) else {
            continue;
        };
        let to_read = avail.min(scratch.len());
        if to_read == 0
            || file.seek(SeekFrom::Start(off)).is_err()
            || file.read_exact(&mut scratch[..to_read]).is_err()
        {
            continue;
        }
        let end = scratch[..to_read]
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(to_read);
        if check_name(
            &scratch[..end],
            &mut seen_get_current,
            &mut seen_handle_scope,
            &mut seen_compile,
        ) {
            return true;
        }
    }
    false
}
