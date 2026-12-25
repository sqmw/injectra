//! Pure-Rust read-only PE architecture, import table, export table, and Electron INTEGRITY resource reader.
mod exports;
mod imports;
mod rsrc;

use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

const MAX_SECTIONS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeArch {
    X86,
    X64,
    Arm64,
}

impl PeArch {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::X86 => "x86",
            Self::X64 => "x64",
            Self::Arm64 => "arm64",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeIntegrityRecord {
    pub file: String,
    pub alg: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeSummary {
    pub arch: PeArch,
    pub asar_integrity: Vec<PeIntegrityRecord>,
    pub exports_msvc_v8: bool,
    pub imported_dlls: Vec<String>,
}

#[derive(Clone, Copy)]
pub(super) struct SectionHeader {
    virtual_size: u32,
    virtual_address: u32,
    raw_size: u32,
    raw_offset: u32,
}

pub(super) fn u16_le(bytes: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(off..off + 2)?.try_into().ok()?,
    ))
}

pub(super) fn u32_le(bytes: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(off..off + 4)?.try_into().ok()?,
    ))
}

pub(super) fn u64_le(bytes: &[u8], off: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        bytes.get(off..off + 8)?.try_into().ok()?,
    ))
}

pub(super) fn rva_to_file_offset(sections: &[SectionHeader], rva: u32) -> Option<(u64, usize)> {
    for sec in sections {
        let span = sec.virtual_size.max(sec.raw_size);
        let end = sec.virtual_address.checked_add(span)?;
        if rva >= sec.virtual_address && rva < end {
            let delta = rva - sec.virtual_address;
            if delta >= sec.raw_size {
                return None;
            }
            let file_off = u64::from(sec.raw_offset).checked_add(u64::from(delta))?;
            let avail = (sec.raw_size - delta) as usize;
            return Some((file_off, avail));
        }
    }
    None
}

pub fn inspect_pe(path: &Path) -> Option<PeSummary> {
    let mut file = File::open(path).ok()?;
    let mut dos = [0u8; 64];
    file.read_exact(&mut dos).ok()?;
    if &dos[0..2] != b"MZ" {
        return None;
    }
    let pe_off = u64::from(u32_le(&dos, 0x3c)?);
    file.seek(SeekFrom::Start(pe_off)).ok()?;
    let mut pe_head = [0u8; 24];
    file.read_exact(&mut pe_head).ok()?;
    if &pe_head[0..4] != b"PE\0\0" {
        return None;
    }
    let machine = u16_le(&pe_head, 4)?;
    let arch = match machine {
        0x014c => PeArch::X86,
        0x8664 => PeArch::X64,
        0xaa64 => PeArch::Arm64,
        _ => return None,
    };
    let num_sections = usize::from(u16_le(&pe_head, 6)?).min(MAX_SECTIONS);
    let opt_size = usize::from(u16_le(&pe_head, 20)?);
    if opt_size > 4096 {
        return Some(PeSummary {
            arch,
            asar_integrity: Vec::new(),
            exports_msvc_v8: false,
            imported_dlls: Vec::new(),
        });
    }
    let mut opt = vec![0u8; opt_size];
    file.read_exact(&mut opt).ok()?;
    let mut sec_buf = vec![0u8; num_sections * 40];
    file.read_exact(&mut sec_buf).ok()?;
    let mut sections = Vec::with_capacity(num_sections);
    for chunk in sec_buf.chunks_exact(40) {
        sections.push(SectionHeader {
            virtual_size: u32_le(chunk, 8)?,
            virtual_address: u32_le(chunk, 12)?,
            raw_size: u32_le(chunk, 16)?,
            raw_offset: u32_le(chunk, 20)?,
        });
    }

    let magic = u16_le(&opt, 0).unwrap_or(0);
    let (data_dir_off, image_base) = match magic {
        0x10b => (96usize, u32_le(&opt, 28).map(u64::from)),
        0x20b => (112usize, u64_le(&opt, 24)),
        _ => {
            return Some(PeSummary {
                arch,
                asar_integrity: Vec::new(),
                exports_msvc_v8: false,
                imported_dlls: Vec::new(),
            });
        }
    };
    let num_dirs = u32_le(&opt, data_dir_off.checked_sub(4)?).unwrap_or(0);
    let exports_msvc_v8 = if num_dirs >= 1 {
        let export_rva = u32_le(&opt, data_dir_off).unwrap_or(0);
        let export_size = u32_le(&opt, data_dir_off + 4).unwrap_or(0);
        exports::parse_exports_msvc_v8(&mut file, &sections, export_rva, export_size)
    } else {
        false
    };
    let (import_rva, import_size) = if num_dirs > 1 {
        let entry = data_dir_off + 8;
        (
            u32_le(&opt, entry).unwrap_or(0),
            u32_le(&opt, entry + 4).unwrap_or(0),
        )
    } else {
        (0, 0)
    };
    let (delay_rva, delay_size) = if num_dirs > 13 {
        let entry = data_dir_off + 13 * 8;
        (
            u32_le(&opt, entry).unwrap_or(0),
            u32_le(&opt, entry + 4).unwrap_or(0),
        )
    } else {
        (0, 0)
    };
    let imported_dlls = imports::parse_imported_dlls(
        &mut file,
        &sections,
        import_rva,
        import_size,
        delay_rva,
        delay_size,
        image_base,
    );
    let asar_integrity = if num_dirs > 2 {
        let rsrc_dir_entry = data_dir_off + 2 * 8;
        let rsrc_rva = u32_le(&opt, rsrc_dir_entry).unwrap_or(0);
        let rsrc_size = u32_le(&opt, rsrc_dir_entry + 4).unwrap_or(0) as usize;
        rsrc::parse_asar_integrity(&mut file, &sections, rsrc_rva, rsrc_size)
    } else {
        Vec::new()
    };

    Some(PeSummary {
        arch,
        asar_integrity,
        exports_msvc_v8,
        imported_dlls,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn build_synthetic_pe(arch: PeArch, integrity_json: Option<&str>) -> Vec<u8> {
        let is_64 = arch != PeArch::X86;
        let machine: u16 = match arch {
            PeArch::X86 => 0x014c,
            PeArch::X64 => 0x8664,
            PeArch::Arm64 => 0xaa64,
        };
        let opt_size: u16 = if is_64 { 240 } else { 224 };
        let pe_off = 0x80usize;
        let rsrc_rva = 0x2000u32;
        let rsrc_raw_off = 0x400u32;

        let mut rsrc = Vec::new();
        if let Some(json) = integrity_json {
            let str_integrity_off = 0x58u32;
            let str_electronasar_off = 0x6cu32;
            let payload_off = 0x88u32;
            rsrc.resize(payload_off as usize, 0);

            rsrc[12..14].copy_from_slice(&1u16.to_le_bytes());
            rsrc[16..20].copy_from_slice(&(0x8000_0000 | str_integrity_off).to_le_bytes());
            rsrc[20..24].copy_from_slice(&(0x8000_0000 | 0x18u32).to_le_bytes());

            rsrc[0x18 + 12..0x18 + 14].copy_from_slice(&1u16.to_le_bytes());
            rsrc[0x18 + 16..0x18 + 20]
                .copy_from_slice(&(0x8000_0000 | str_electronasar_off).to_le_bytes());
            rsrc[0x18 + 20..0x18 + 24].copy_from_slice(&(0x8000_0000 | 0x30u32).to_le_bytes());

            rsrc[0x30 + 14..0x30 + 16].copy_from_slice(&1u16.to_le_bytes());
            rsrc[0x30 + 16..0x30 + 20].copy_from_slice(&1033u32.to_le_bytes());
            rsrc[0x30 + 20..0x30 + 24].copy_from_slice(&0x48u32.to_le_bytes());

            rsrc[0x48..0x4c].copy_from_slice(&(rsrc_rva + payload_off).to_le_bytes());
            rsrc[0x4c..0x50].copy_from_slice(&(json.len() as u32).to_le_bytes());

            let write_u16_str = |buf: &mut [u8], off: usize, s: &str| {
                let units: Vec<u16> = s.encode_utf16().collect();
                buf[off..off + 2].copy_from_slice(&(units.len() as u16).to_le_bytes());
                for (i, u) in units.into_iter().enumerate() {
                    buf[off + 2 + i * 2..off + 4 + i * 2].copy_from_slice(&u.to_le_bytes());
                }
            };
            write_u16_str(&mut rsrc, str_integrity_off as usize, "INTEGRITY");
            write_u16_str(&mut rsrc, str_electronasar_off as usize, "ELECTRONASAR");
            rsrc.extend_from_slice(json.as_bytes());
        }

        let mut img = vec![0u8; rsrc_raw_off as usize + rsrc.len()];
        img[0..2].copy_from_slice(b"MZ");
        img[0x3c..0x40].copy_from_slice(&(pe_off as u32).to_le_bytes());
        img[pe_off..pe_off + 4].copy_from_slice(b"PE\0\0");
        img[pe_off + 4..pe_off + 6].copy_from_slice(&machine.to_le_bytes());
        let num_sections: u16 = if rsrc.is_empty() { 0 } else { 1 };
        img[pe_off + 6..pe_off + 8].copy_from_slice(&num_sections.to_le_bytes());
        img[pe_off + 20..pe_off + 22].copy_from_slice(&opt_size.to_le_bytes());

        let opt_off = pe_off + 24;
        let magic: u16 = if is_64 { 0x20b } else { 0x10b };
        img[opt_off..opt_off + 2].copy_from_slice(&magic.to_le_bytes());
        let dd_off = opt_off + if is_64 { 112 } else { 96 };
        img[dd_off - 4..dd_off].copy_from_slice(&16u32.to_le_bytes());
        if !rsrc.is_empty() {
            img[dd_off + 16..dd_off + 20].copy_from_slice(&rsrc_rva.to_le_bytes());
            img[dd_off + 20..dd_off + 24].copy_from_slice(&(rsrc.len() as u32).to_le_bytes());
            let sec_off = opt_off + usize::from(opt_size);
            img[sec_off..sec_off + 5].copy_from_slice(b".rsrc");
            img[sec_off + 8..sec_off + 12].copy_from_slice(&(rsrc.len() as u32).to_le_bytes());
            img[sec_off + 12..sec_off + 16].copy_from_slice(&rsrc_rva.to_le_bytes());
            img[sec_off + 16..sec_off + 20].copy_from_slice(&(rsrc.len() as u32).to_le_bytes());
            img[sec_off + 20..sec_off + 24].copy_from_slice(&rsrc_raw_off.to_le_bytes());
            img[rsrc_raw_off as usize..].copy_from_slice(&rsrc);
        }
        img
    }

    #[test]
    fn parses_pe32_and_pe64_arch_and_electron_integrity_resource() {
        let dir = std::env::temp_dir().join(format!(
            "injectra-pe-unit-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();

        let json = r#"[{"file":"resources\\app.asar","alg":"sha256","value":"deadbeef"}]"#;
        let pe64_path = dir.join("app64.exe");
        fs::write(&pe64_path, build_synthetic_pe(PeArch::X64, Some(json))).unwrap();
        let s64 = inspect_pe(&pe64_path).expect("valid PE64");
        assert_eq!(s64.arch, PeArch::X64);
        assert_eq!(s64.asar_integrity.len(), 1);
        assert_eq!(s64.asar_integrity[0].file, r"resources\app.asar");
        assert_eq!(s64.asar_integrity[0].value, "deadbeef");

        let pe32_path = dir.join("app32.exe");
        fs::write(&pe32_path, build_synthetic_pe(PeArch::X86, None)).unwrap();
        let s32 = inspect_pe(&pe32_path).expect("valid PE32");
        assert_eq!(s32.arch, PeArch::X86);
        assert!(s32.asar_integrity.is_empty());

        let invalid = dir.join("not_pe.bin");
        fs::write(&invalid, b"not a PE").unwrap();
        assert!(inspect_pe(&invalid).is_none());

        let v8_dll = dir.join("v8_engine.dll");
        fs::write(
            &v8_dll,
            build_synthetic_pe_with_exports(
                PeArch::X64,
                &[
                    "?GetCurrent@Isolate@v8@@SAPEAV12@XZ",
                    "??0HandleScope@v8@@QEAA@PEAVIsolate@1@@Z",
                    "?Compile@Script@v8@@SA?AV?$MaybeLocal@VScript@v8@@@2@V?$Local@VContext@v8@@@2@V?$Local@VString@v8@@@2@PEAVScriptOrigin@2@@Z",
                ],
            ),
        )
        .unwrap();
        let s_v8 = inspect_pe(&v8_dll).expect("valid PE64 with exports");
        assert!(s_v8.exports_msvc_v8);

        let non_v8_dll = dir.join("other32.dll");
        fs::write(
            &non_v8_dll,
            build_synthetic_pe_with_exports(PeArch::X86, &["DllGetClassObject", "CreateWebView"]),
        )
        .unwrap();
        let s_non_v8 = inspect_pe(&non_v8_dll).expect("valid PE32 with non-V8 exports");
        assert!(!s_non_v8.exports_msvc_v8);

        let imp64 = dir.join("qt_host64.exe");
        fs::write(
            &imp64,
            build_synthetic_pe_with_imports(
                PeArch::X64,
                &["Qt6WebEngineCore.dll", "KERNEL32.dll"],
                &["WebView2Loader.dll", "qt6webenginecore.dll"],
            ),
        )
        .unwrap();
        let s_imp64 = inspect_pe(&imp64).expect("valid PE64 with imports");
        assert_eq!(
            s_imp64.imported_dlls,
            vec!["Qt6WebEngineCore.dll", "KERNEL32.dll", "WebView2Loader.dll"]
        );

        let imp32 = dir.join("jcef_host32.exe");
        fs::write(
            &imp32,
            build_synthetic_pe_with_imports(PeArch::X86, &["libcef.dll"], &["jcef.dll"]),
        )
        .unwrap();
        let s_imp32 = inspect_pe(&imp32).expect("valid PE32 with imports");
        assert_eq!(s_imp32.imported_dlls, vec!["libcef.dll", "jcef.dll"]);

        let _ = fs::remove_dir_all(&dir);
    }

    fn build_synthetic_pe_with_imports(
        arch: PeArch,
        imports: &[&str],
        delay_imports: &[&str],
    ) -> Vec<u8> {
        let is_64 = arch != PeArch::X86;
        let machine: u16 = match arch {
            PeArch::X86 => 0x014c,
            PeArch::X64 => 0x8664,
            PeArch::Arm64 => 0xaa64,
        };
        let opt_size: u16 = if is_64 { 240 } else { 224 };
        let pe_off = 0x80usize;
        let idata_rva = 0x4000u32;
        let idata_raw_off = 0x400u32;

        let imp_table_len = (imports.len() + 1) * 20;
        let delay_rel = imp_table_len;
        let delay_table_len = (delay_imports.len() + 1) * 32;
        let mut idata = vec![0u8; imp_table_len + delay_table_len];

        for (idx, dll) in imports.iter().enumerate() {
            let name_rel = idata.len() as u32;
            let entry = idx * 20;
            idata[entry + 12..entry + 16].copy_from_slice(&(idata_rva + name_rel).to_le_bytes());
            idata[entry + 16..entry + 20].copy_from_slice(&1u32.to_le_bytes());
            idata.extend_from_slice(dll.as_bytes());
            idata.push(0);
        }
        for (idx, dll) in delay_imports.iter().enumerate() {
            let name_rel = idata.len() as u32;
            let entry = delay_rel + idx * 32;
            idata[entry..entry + 4].copy_from_slice(&1u32.to_le_bytes()); // dlattrRva = 1
            idata[entry + 4..entry + 8].copy_from_slice(&(idata_rva + name_rel).to_le_bytes());
            idata.extend_from_slice(dll.as_bytes());
            idata.push(0);
        }

        let mut img = vec![0u8; idata_raw_off as usize + idata.len()];
        img[0..2].copy_from_slice(b"MZ");
        img[0x3c..0x40].copy_from_slice(&(pe_off as u32).to_le_bytes());
        img[pe_off..pe_off + 4].copy_from_slice(b"PE\0\0");
        img[pe_off + 4..pe_off + 6].copy_from_slice(&machine.to_le_bytes());
        img[pe_off + 6..pe_off + 8].copy_from_slice(&1u16.to_le_bytes());
        img[pe_off + 20..pe_off + 22].copy_from_slice(&opt_size.to_le_bytes());

        let opt_off = pe_off + 24;
        let magic: u16 = if is_64 { 0x20b } else { 0x10b };
        img[opt_off..opt_off + 2].copy_from_slice(&magic.to_le_bytes());
        let dd_off = opt_off + if is_64 { 112 } else { 96 };
        img[dd_off - 4..dd_off].copy_from_slice(&16u32.to_le_bytes());
        // data_dir[1] = Import Table
        img[dd_off + 8..dd_off + 12].copy_from_slice(&idata_rva.to_le_bytes());
        img[dd_off + 12..dd_off + 16].copy_from_slice(&(imp_table_len as u32).to_le_bytes());
        // data_dir[13] = Delay Import Descriptor
        img[dd_off + 13 * 8..dd_off + 13 * 8 + 4]
            .copy_from_slice(&(idata_rva + delay_rel as u32).to_le_bytes());
        img[dd_off + 13 * 8 + 4..dd_off + 13 * 8 + 8]
            .copy_from_slice(&(delay_table_len as u32).to_le_bytes());

        let sec_off = opt_off + usize::from(opt_size);
        img[sec_off..sec_off + 6].copy_from_slice(b".idata");
        img[sec_off + 8..sec_off + 12].copy_from_slice(&(idata.len() as u32).to_le_bytes());
        img[sec_off + 12..sec_off + 16].copy_from_slice(&idata_rva.to_le_bytes());
        img[sec_off + 16..sec_off + 20].copy_from_slice(&(idata.len() as u32).to_le_bytes());
        img[sec_off + 20..sec_off + 24].copy_from_slice(&idata_raw_off.to_le_bytes());
        img[idata_raw_off as usize..].copy_from_slice(&idata);
        img
    }

    fn build_synthetic_pe_with_exports(arch: PeArch, names: &[&str]) -> Vec<u8> {
        let is_64 = arch != PeArch::X86;
        let machine: u16 = match arch {
            PeArch::X86 => 0x014c,
            PeArch::X64 => 0x8664,
            PeArch::Arm64 => 0xaa64,
        };
        let opt_size: u16 = if is_64 { 240 } else { 224 };
        let pe_off = 0x80usize;
        let edata_rva = 0x3000u32;
        let edata_raw_off = 0x400u32;

        let str_table_rel = 40 + names.len() * 4;
        let mut edata = vec![0u8; str_table_rel];
        edata[24..28].copy_from_slice(&(names.len() as u32).to_le_bytes());
        edata[32..36].copy_from_slice(&(edata_rva + 40).to_le_bytes());
        for (idx, name) in names.iter().enumerate() {
            let str_rel = edata.len() as u32;
            edata[40 + idx * 4..44 + idx * 4].copy_from_slice(&(edata_rva + str_rel).to_le_bytes());
            edata.extend_from_slice(name.as_bytes());
            edata.push(0);
        }

        let mut img = vec![0u8; edata_raw_off as usize + edata.len()];
        img[0..2].copy_from_slice(b"MZ");
        img[0x3c..0x40].copy_from_slice(&(pe_off as u32).to_le_bytes());
        img[pe_off..pe_off + 4].copy_from_slice(b"PE\0\0");
        img[pe_off + 4..pe_off + 6].copy_from_slice(&machine.to_le_bytes());
        img[pe_off + 6..pe_off + 8].copy_from_slice(&1u16.to_le_bytes());
        img[pe_off + 20..pe_off + 22].copy_from_slice(&opt_size.to_le_bytes());

        let opt_off = pe_off + 24;
        let magic: u16 = if is_64 { 0x20b } else { 0x10b };
        img[opt_off..opt_off + 2].copy_from_slice(&magic.to_le_bytes());
        let dd_off = opt_off + if is_64 { 112 } else { 96 };
        img[dd_off - 4..dd_off].copy_from_slice(&16u32.to_le_bytes());
        img[dd_off..dd_off + 4].copy_from_slice(&edata_rva.to_le_bytes());
        img[dd_off + 4..dd_off + 8].copy_from_slice(&(edata.len() as u32).to_le_bytes());

        let sec_off = opt_off + usize::from(opt_size);
        img[sec_off..sec_off + 6].copy_from_slice(b".edata");
        img[sec_off + 8..sec_off + 12].copy_from_slice(&(edata.len() as u32).to_le_bytes());
        img[sec_off + 12..sec_off + 16].copy_from_slice(&edata_rva.to_le_bytes());
        img[sec_off + 16..sec_off + 20].copy_from_slice(&(edata.len() as u32).to_le_bytes());
        img[sec_off + 20..sec_off + 24].copy_from_slice(&edata_raw_off.to_le_bytes());
        img[edata_raw_off as usize..].copy_from_slice(&edata);
        img
    }
}
