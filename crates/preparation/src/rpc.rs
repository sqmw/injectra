//! Materialized helper runner for stateless Node ops (with lazy tool checks) and macOS platform.py.
use crate::{
    invalid,
    workspace::{private_dir, private_write, sha},
};
use injectra_core::{Error, ErrorKind, Result};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NodeTool {
    None,
    Acorn,
    Resedit,
}

fn cache() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("INJECTRA_CACHE_DIR").filter(|v| !v.is_empty()) {
        return Ok(p.into());
    }
    if let Some(p) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(p).join("injectra"));
    }
    #[cfg(windows)]
    {
        if let Some(p) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return Ok(PathBuf::from(p).join("injectra"));
        }
        if let Some(p) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
            return Ok(PathBuf::from(p).join(".cache").join("injectra"));
        }
    }
    let root = std::env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(|p| PathBuf::from(p).join(".cache"))
        .ok_or_else(|| invalid("No cache location"))?;
    Ok(root.join("injectra"))
}

fn helper_sources() -> Vec<(&'static str, &'static str)> {
    let mut sources = vec![
        ("node_ops.mjs", include_str!("../helper/node_ops.mjs")),
        ("entry.mjs", include_str!("../helper/entry.mjs")),
        ("archive.mjs", include_str!("../helper/archive.mjs")),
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

pub(crate) fn materialize_helpers() -> Result<PathBuf> {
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
    Ok(root)
}

pub(crate) fn ensure_supported_host() -> Result<()> {
    let ok = (std::env::consts::OS == "macos" && std::env::consts::ARCH == "aarch64")
        || (std::env::consts::OS == "windows"
            && matches!(std::env::consts::ARCH, "x86_64" | "x86"));
    if !ok {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Preparation supports macOS Apple Silicon and Windows x64/x86 only",
        ));
    }
    Ok(())
}

fn resolve_tools_dir(required: NodeTool) -> Result<Option<PathBuf>> {
    if required == NodeTool::None {
        return Ok(None);
    }
    let tools = std::env::var_os("INJECTRA_PREPARATION_TOOLS")
        .map(PathBuf::from)
        .unwrap_or(cache()?.join("preparation-tools"));
    let marker = match required {
        NodeTool::None => unreachable!(),
        NodeTool::Acorn => tools.join("node_modules/acorn/package.json"),
        NodeTool::Resedit => tools.join("node_modules/resedit/package.json"),
    };
    if !marker.is_file() {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "Preparation tools are missing; set INJECTRA_PREPARATION_TOOLS or, in a source checkout, run make setup-preparation / node scripts/setup-preparation-tools.mjs",
        ));
    }
    Ok(Some(tools))
}

fn parse_helper_json<T: DeserializeOwned>(
    stdout: &[u8],
    stderr: &[u8],
    success: bool,
    label: &str,
) -> Result<T> {
    let value: Value = serde_json::from_slice(stdout).map_err(|e| {
        Error::prepare(
            ErrorKind::Protocol,
            format!(
                "{label} returned no valid result: {}",
                String::from_utf8_lossy(stderr)
            ),
        )
        .caused_by(e)
    })?;
    if !success || value["ok"] != true {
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

pub(crate) fn run_node_op<T: DeserializeOwned>(required: NodeTool, request: Value) -> Result<T> {
    ensure_supported_host()?;
    let tools = resolve_tools_dir(required)?;
    let helper_dir = materialize_helpers()?;
    let mut cmd = Command::new(std::env::var_os("INJECTRA_NODE").unwrap_or_else(|| "node".into()));
    cmd.arg(helper_dir.join("node_ops.mjs"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(tools_dir) = tools {
        cmd.env("INJECTRA_PREPARATION_TOOLS", tools_dir);
    }
    let mut child = cmd.spawn()?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&request).map_err(|e| invalid(e.to_string()))?)?;
    let output = child.wait_with_output()?;
    parse_helper_json(
        &output.stdout,
        &output.stderr,
        output.status.success(),
        "Preparation Node helper",
    )
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn run_macos_platform<T: DeserializeOwned>(
    op: &str,
    app: &Path,
    payload: Option<&Value>,
) -> Result<T> {
    ensure_supported_host()?;
    let helper_dir = materialize_helpers()?;
    let mut cmd = Command::new("/usr/bin/python3");
    cmd.arg(helper_dir.join("platform.py"))
        .arg(op)
        .arg(app)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    if let Some(body) = payload {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(&serde_json::to_vec(body).map_err(|e| invalid(e.to_string()))?)?;
    } else {
        drop(child.stdin.take());
    }
    let output = child.wait_with_output()?;
    parse_helper_json(
        &output.stdout,
        &output.stderr,
        output.status.success(),
        "macOS platform helper",
    )
}
