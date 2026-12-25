use crate::{invalid, private_dir, private_write, sha};
use injectra_core::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct StagedReplacement {
    pub(crate) rel: String,
    #[serde(default)]
    pub(crate) staged_path: Option<String>,
    pub(crate) sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct StageResponse {
    pub(crate) replacements: Vec<StagedReplacement>,
    #[serde(default)]
    pub(crate) signing_nested: Vec<String>,
    #[serde(default)]
    pub(crate) excluded_unsealed: Vec<String>,
    pub(crate) baseline: BTreeMap<String, String>,
    pub(crate) package_hash: String,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct FinishResponse {
    pub(crate) changes: Vec<Value>,
    #[serde(default)]
    pub(crate) excluded_unsealed: Vec<String>,
}

fn cache() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("INJECTRA_CACHE_DIR") {
        return Ok(p.into());
    }
    if let Some(p) = std::env::var_os("XDG_CACHE_HOME") {
        return Ok(PathBuf::from(p).join("injectra"));
    }
    #[cfg(windows)]
    {
        if let Some(p) = std::env::var_os("LOCALAPPDATA") {
            return Ok(PathBuf::from(p).join("injectra"));
        }
        if let Some(p) = std::env::var_os("USERPROFILE") {
            return Ok(PathBuf::from(p).join(".cache").join("injectra"));
        }
    }
    let root = std::env::var_os("HOME")
        .map(|p| PathBuf::from(p).join(".cache"))
        .ok_or_else(|| invalid("No cache location"))?;
    Ok(root.join("injectra"))
}

fn helper_sources() -> Vec<(&'static str, &'static str)> {
    let mut sources = vec![
        ("prepare.mjs", include_str!("../helper/prepare.mjs")),
        ("entry.mjs", include_str!("../helper/entry.mjs")),
        ("archive.mjs", include_str!("../helper/archive.mjs")),
        ("bootstrap.cjs", injectra_bootstrap::BOOTSTRAP_SOURCE),
        ("evaluation.cjs", injectra_bootstrap::EVALUATION_SOURCE),
    ];
    if cfg!(target_os = "macos") {
        sources.push(("platform.py", include_str!("../helper/platform.py")));
    } else if cfg!(windows) {
        sources.push(("copy_tree.mjs", include_str!("../helper/copy_tree.mjs")));
        sources.push((
            "pe_integrity.mjs",
            include_str!("../helper/pe_integrity.mjs"),
        ));
    }
    sources
}

pub(crate) fn helper() -> Result<PathBuf> {
    let sources = helper_sources();
    let version = sha(sources
        .iter()
        .flat_map(|(_, s)| s.as_bytes())
        .copied()
        .collect::<Vec<_>>()
        .as_slice());
    let root = cache()?.join("preparation-helpers").join(version);
    private_dir(&root)?;
    for (name, source) in sources {
        let p = root.join(name);
        if p.exists() {
            if fs::read(&p)? != source.as_bytes() {
                return Err(invalid("Materialized helper changed unexpectedly"));
            }
        } else {
            private_write(&p, source.as_bytes())?;
        }
    }
    Ok(root.join("prepare.mjs"))
}

fn is_supported_host() -> bool {
    (std::env::consts::OS == "macos" && std::env::consts::ARCH == "aarch64")
        || (std::env::consts::OS == "windows" && matches!(std::env::consts::ARCH, "x86_64" | "x86"))
}

pub(crate) fn run<T: DeserializeOwned>(request: Value) -> Result<T> {
    if !is_supported_host() {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Preparation supports macOS Apple Silicon and Windows x64/x86 only",
        ));
    }
    let tools = std::env::var_os("INJECTRA_PREPARATION_TOOLS")
        .map(PathBuf::from)
        .unwrap_or(cache()?.join("preparation-tools"));
    let base_ok = tools.join("node_modules/acorn/package.json").is_file();
    let win_ok = !cfg!(windows) || tools.join("node_modules/resedit/package.json").is_file();
    if !base_ok || !win_ok {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Preparation tools are missing; run make setup-preparation (or set INJECTRA_PREPARATION_TOOLS)",
        ));
    }
    let mut child =
        Command::new(std::env::var_os("INJECTRA_NODE").unwrap_or_else(|| "node".into()))
            .arg(helper()?)
            .env("INJECTRA_PREPARATION_TOOLS", tools)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&request).map_err(|e| invalid(e.to_string()))?)?;
    let output = child.wait_with_output()?;
    let value: Value = serde_json::from_slice(&output.stdout).map_err(|e| {
        Error::prepare(
            ErrorKind::Protocol,
            format!(
                "Preparation helper returned no valid result: {}",
                String::from_utf8_lossy(&output.stderr)
            ),
        )
        .caused_by(e)
    })?;
    if !output.status.success() || value["ok"] != true {
        let kind = if value["kind"] == "Unsupported" {
            ErrorKind::Unsupported
        } else {
            ErrorKind::Io
        };
        return Err(Error::prepare(
            kind,
            value["message"].as_str().unwrap_or("Preparation failed"),
        ));
    }
    serde_json::from_value(value["value"].clone())
        .map_err(|e| Error::prepare(ErrorKind::Protocol, "Invalid preparation result").caused_by(e))
}
