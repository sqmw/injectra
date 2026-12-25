//! Pure-Rust read-only Electron ASAR and entry probing (delegating archive decoding to `injectra-asar`).
use injectra_asar::{AsarArchive, is_safe_relative};
use serde::Serialize;
use serde_json::Value;
use std::{fs::File, io::Read, path::Path};

const MAX_ENTRY_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PackageSummary {
    pub layout: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main_entry: Option<String>,
    pub entry_kind: &'static str,
}

fn read_bounded(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let file = File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > limit {
        return None;
    }
    let mut buf = Vec::with_capacity(meta.len() as usize);
    file.take(limit + 1).read_to_end(&mut buf).ok()?;
    if buf.len() as u64 > limit {
        return None;
    }
    Some(buf)
}

enum ReadEntry {
    Direct(Vec<u8>),
    NestedAsar(Vec<u8>),
}

fn read_dir_entry(base: &Path, rel_path: &str) -> Option<ReadEntry> {
    if !is_safe_relative(rel_path) {
        return None;
    }
    let parts: Vec<&str> = rel_path.split('/').collect();
    for i in 0..parts.len().saturating_sub(1) {
        if parts[i].ends_with(".asar") {
            let mut archive_path = base.to_path_buf();
            for p in &parts[..=i] {
                archive_path.push(p);
            }
            if archive_path.is_file() {
                let real_base = base.canonicalize().ok()?;
                let real_archive = archive_path.canonicalize().ok()?;
                if !real_archive.starts_with(&real_base) {
                    return None;
                }
                let inner = parts[i + 1..].join("/");
                let archive = AsarArchive::open(&real_archive).ok()?;
                return archive
                    .read_entry_bounded(&inner, MAX_ENTRY_BYTES)
                    .ok()
                    .map(ReadEntry::NestedAsar);
            }
        }
    }
    let real_base = base.canonicalize().ok()?;
    let candidate = base.join(rel_path).canonicalize().ok()?;
    if !candidate.starts_with(&real_base) {
        return None;
    }
    read_bounded(&candidate, MAX_ENTRY_BYTES).map(ReadEntry::Direct)
}

fn classify_entry(main: &str, is_module_pkg: bool, entry: &ReadEntry) -> (&'static str, bool) {
    let lower = main.to_ascii_lowercase();
    let is_nested = matches!(entry, ReadEntry::NestedAsar(_));
    let bytes = match entry {
        ReadEntry::Direct(b) | ReadEntry::NestedAsar(b) => b,
    };
    if lower.ends_with(".jsc") || lower.ends_with(".bin") {
        return ("bytecode-or-packed", is_nested);
    }
    if !(lower.ends_with(".js") || lower.ends_with(".cjs") || lower.ends_with(".mjs")) {
        return ("bytecode-or-packed", is_nested);
    }
    if !is_nested && (std::str::from_utf8(bytes).is_err() || bytes.contains(&0)) {
        return ("bytecode-or-packed", false);
    }
    if lower.ends_with(".mjs") || (is_module_pkg && !lower.ends_with(".cjs")) {
        return ("esm", is_nested);
    }
    if is_nested {
        ("commonjs-delegate", true)
    } else {
        ("commonjs", false)
    }
}

fn candidate_paths(main: &str) -> Vec<String> {
    let file_name = main.rsplit('/').next().unwrap_or(main);
    if file_name.contains('.') {
        vec![main.to_owned()]
    } else {
        vec![
            main.to_owned(),
            format!("{main}.js"),
            format!("{main}.cjs"),
            format!("{main}.mjs"),
            format!("{main}/index.js"),
            format!("{main}/index.mjs"),
        ]
    }
}

pub(crate) fn probe_electron_package(resources_dir: &Path) -> PackageSummary {
    let asar_path = resources_dir.join("app.asar");
    let dir_pkg_path = resources_dir.join("app/package.json");
    let has_asar = asar_path.is_file();
    let has_dir = dir_pkg_path.is_file();
    if has_asar && has_dir {
        return PackageSummary {
            layout: "ambiguous",
            main_entry: None,
            entry_kind: "unknown",
        };
    }
    if !has_asar && !has_dir {
        return PackageSummary {
            layout: "missing",
            main_entry: None,
            entry_kind: "missing",
        };
    }

    let (base_layout, pkg_bytes, archive_opt) = if has_asar {
        let Ok(archive) = AsarArchive::open(&asar_path) else {
            return PackageSummary {
                layout: "asar",
                main_entry: None,
                entry_kind: "bytecode-or-packed",
            };
        };
        let Ok(pkg) = archive.read_entry_bounded("package.json", MAX_ENTRY_BYTES) else {
            return PackageSummary {
                layout: "asar",
                main_entry: None,
                entry_kind: "missing",
            };
        };
        ("asar", pkg, Some(archive))
    } else {
        let Some(pkg) = read_bounded(&dir_pkg_path, MAX_ENTRY_BYTES) else {
            return PackageSummary {
                layout: "directory",
                main_entry: None,
                entry_kind: "missing",
            };
        };
        ("directory", pkg, None)
    };

    let Ok(pkg_json) = serde_json::from_slice::<Value>(&pkg_bytes) else {
        return PackageSummary {
            layout: base_layout,
            main_entry: None,
            entry_kind: "bytecode-or-packed",
        };
    };
    let is_module_pkg = pkg_json.get("type").and_then(Value::as_str) == Some("module");
    let raw_main = pkg_json
        .get("main")
        .and_then(Value::as_str)
        .unwrap_or("index.js")
        .trim_start_matches("./");
    let normalized_main = raw_main.replace('\\', "/");
    if normalized_main.is_empty() || !is_safe_relative(&normalized_main) {
        return PackageSummary {
            layout: base_layout,
            main_entry: None,
            entry_kind: "unknown",
        };
    }

    let app_dir = resources_dir.join("app");
    for candidate in candidate_paths(&normalized_main) {
        let found = if let Some(ref archive) = archive_opt {
            archive
                .read_entry_bounded(&candidate, MAX_ENTRY_BYTES)
                .ok()
                .map(ReadEntry::Direct)
        } else {
            read_dir_entry(&app_dir, &candidate)
        };
        if let Some(entry) = found {
            let (entry_kind, is_nested) = classify_entry(&candidate, is_module_pkg, &entry);
            let layout = if is_nested {
                "nested-asar"
            } else {
                base_layout
            };
            return PackageSummary {
                layout,
                main_entry: Some(candidate),
                entry_kind,
            };
        }
    }

    let lower = normalized_main.to_ascii_lowercase();
    let entry_kind = if lower.ends_with(".jsc") || lower.ends_with(".bin") {
        "bytecode-or-packed"
    } else {
        "missing"
    };
    PackageSummary {
        layout: base_layout,
        main_entry: Some(normalized_main),
        entry_kind,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use injectra_asar::encode_pickle_header;
    use serde_json::json;
    use std::{fs, path::PathBuf};

    fn build_asar(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut payload = Vec::new();
        let mut map = serde_json::Map::new();
        for (name, bytes) in files {
            let offset = payload.len();
            payload.extend_from_slice(bytes);
            map.insert(
                (*name).to_owned(),
                json!({ "size": bytes.len(), "offset": offset.to_string() }),
            );
        }
        let header_json = serde_json::to_string(&json!({ "files": map })).unwrap();
        let mut out = encode_pickle_header(&header_json);
        out.extend_from_slice(&payload);
        out
    }

    fn temp_resources(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "injectra-asar-probe-{tag}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn classifies_cjs_esm_jsc_and_nested_asar_packages() {
        let dir_cjs = temp_resources("cjs");
        let pkg_cjs = br#"{"name":"app","main":"main.js"}"#;
        fs::write(
            dir_cjs.join("app.asar"),
            build_asar(&[("package.json", pkg_cjs), ("main.js", b"console.log(1);")]),
        )
        .unwrap();
        assert_eq!(
            probe_electron_package(&dir_cjs),
            PackageSummary {
                layout: "asar",
                main_entry: Some("main.js".into()),
                entry_kind: "commonjs",
            }
        );
        let _ = fs::remove_dir_all(&dir_cjs);

        let dir_esm = temp_resources("esm");
        let pkg_esm = br#"{"name":"app","type":"module","main":"index.js"}"#;
        fs::write(
            dir_esm.join("app.asar"),
            build_asar(&[("package.json", pkg_esm), ("index.js", b"export {};")]),
        )
        .unwrap();
        assert_eq!(probe_electron_package(&dir_esm).entry_kind, "esm");
        let _ = fs::remove_dir_all(&dir_esm);

        let dir_jsc = temp_resources("jsc");
        let pkg_jsc = br#"{"name":"app","main":"main.jsc"}"#;
        fs::write(
            dir_jsc.join("app.asar"),
            build_asar(&[("package.json", pkg_jsc), ("main.jsc", &[0, 1, 2, 3])]),
        )
        .unwrap();
        assert_eq!(
            probe_electron_package(&dir_jsc).entry_kind,
            "bytecode-or-packed"
        );
        let _ = fs::remove_dir_all(&dir_jsc);

        let dir_nested = temp_resources("nested");
        fs::create_dir_all(dir_nested.join("app")).unwrap();
        fs::write(
            dir_nested.join("app/package.json"),
            br#"{"name":"nested","main":"core.asar/index.js"}"#,
        )
        .unwrap();
        fs::write(
            dir_nested.join("app/core.asar"),
            build_asar(&[("index.js", b"\xde\xad\xbe\xef")]),
        )
        .unwrap();
        assert_eq!(
            probe_electron_package(&dir_nested),
            PackageSummary {
                layout: "nested-asar",
                main_entry: Some("core.asar/index.js".into()),
                entry_kind: "commonjs-delegate",
            }
        );
        let _ = fs::remove_dir_all(&dir_nested);
    }

    #[test]
    fn rejects_malformed_asar_header_missing_pickle_overhead() {
        let dir = temp_resources("bad-header");
        let json = br#"{"files":{}}"#;
        let json_len = json.len() as u32;
        let mut bad = Vec::new();
        bad.extend_from_slice(&4u32.to_le_bytes());
        bad.extend_from_slice(&json_len.to_le_bytes());
        bad.extend_from_slice(&(json_len + 4).to_le_bytes());
        bad.extend_from_slice(&json_len.to_le_bytes());
        bad.extend_from_slice(json);
        let asar_path = dir.join("bad.asar");
        fs::write(&asar_path, bad).unwrap();
        assert!(AsarArchive::open(&asar_path).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn classifies_bytenode_js_stub_as_commonjs_and_binary_js_as_bytecode() {
        let dir_stub = temp_resources("bytenode-stub");
        fs::write(
            dir_stub.join("app.asar"),
            build_asar(&[
                ("package.json", br#"{"name":"app","main":"main.js"}"#),
                (
                    "main.js",
                    b"'use strict';\nrequire('bytenode');\nrequire('./main.jsc');\n",
                ),
            ]),
        )
        .unwrap();
        assert_eq!(probe_electron_package(&dir_stub).entry_kind, "commonjs");
        let _ = fs::remove_dir_all(&dir_stub);

        let dir_bin_js = temp_resources("binary-js");
        fs::write(
            dir_bin_js.join("app.asar"),
            build_asar(&[
                ("package.json", br#"{"name":"app","main":"main.js"}"#),
                ("main.js", &[0xff, 0xfe, 0x00, 0x01]),
            ]),
        )
        .unwrap();
        assert_eq!(
            probe_electron_package(&dir_bin_js).entry_kind,
            "bytecode-or-packed"
        );
        let _ = fs::remove_dir_all(&dir_bin_js);

        let dir_bin_mjs = temp_resources("binary-mjs");
        fs::write(
            dir_bin_mjs.join("app.asar"),
            build_asar(&[
                ("package.json", br#"{"name":"app","main":"main.mjs"}"#),
                ("main.mjs", &[0xff, 0x00, 0x42]),
            ]),
        )
        .unwrap();
        assert_eq!(
            probe_electron_package(&dir_bin_mjs).entry_kind,
            "bytecode-or-packed"
        );
        let _ = fs::remove_dir_all(&dir_bin_mjs);
    }
}
