use injectra_core::{Error, ErrorKind, Result};
use std::{fs, path::PathBuf};
const COMMON: &[(&str, &str)] = &[
    (
        "request_runner.py",
        include_str!("../helper/request_runner.py"),
    ),
    ("rpc_io.py", include_str!("../helper/rpc_io.py")),
    ("main.py", include_str!("../helper/main.py")),
    ("connection.py", include_str!("../helper/connection.py")),
    ("errors.py", include_str!("../helper/errors.py")),
    (
        "session_model.py",
        include_str!("../helper/session_model.py"),
    ),
    (
        "session_store.py",
        include_str!("../helper/session_store.py"),
    ),
    ("contracts.py", include_str!("../helper/contracts.py")),
    ("transport.py", include_str!("../helper/transport.py")),
    ("targets.py", include_str!("../helper/targets.py")),
    ("target_macos.py", include_str!("../helper/target_macos.py")),
    (
        "target_macos_identity.js",
        include_str!("../helper/target_macos_identity.js"),
    ),
    ("deadline.py", include_str!("../helper/deadline.py")),
    (
        "bootstrap_macos.js",
        include_str!("../helper/bootstrap_macos.js"),
    ),
    (
        "session_register.py",
        include_str!("../helper/session_register.py"),
    ),
    (
        "session_launch.py",
        include_str!("../helper/session_launch.py"),
    ),
    (
        "session_verify.py",
        include_str!("../helper/session_verify.py"),
    ),
    ("session_ops.py", include_str!("../helper/session_ops.py")),
    ("package.json", include_str!("../helper/package.json")),
    (
        "target_windows.py",
        include_str!("../helper/target_windows.py"),
    ),
    ("v8_windows.js", include_str!("../helper/v8_windows.js")),
    ("v8_attach.py", include_str!("../helper/v8_attach.py")),
];
pub(crate) fn cache() -> Result<PathBuf> {
    if let Some(value) = std::env::var_os("INJECTRA_CACHE_DIR").filter(|v| !v.is_empty()) {
        return Ok(value.into());
    }
    if let Some(value) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(value).join("injectra"));
    }
    #[cfg(windows)]
    {
        if let Some(value) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return Ok(PathBuf::from(value).join("injectra"));
        }
        if let Some(value) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
            return Ok(PathBuf::from(value).join(".cache").join("injectra"));
        }
    }
    let root = PathBuf::from(
        std::env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .ok_or("HOME unavailable")?,
    )
    .join(".cache");
    Ok(root.join("injectra"))
}
pub(crate) fn materialize(extra: &[(&str, &str)]) -> Result<PathBuf> {
    let mut hash = 0xcbf29ce484222325u64;
    for (name, source) in COMMON.iter().chain(extra.iter()) {
        for byte in name.bytes().chain(source.bytes()) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }
    let root = cache()?.join("frida/helpers").join(format!("{hash:016x}"));
    fs::create_dir_all(&root)?;
    for (name, source) in COMMON.iter().chain(extra.iter()) {
        if name.contains('/') || name.contains('\\') || name.starts_with('.') {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "invalid embedded helper resource",
            ));
        }
        let path = root.join(name);
        if path.exists() {
            if fs::read_to_string(&path)? != *source {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "Cached helper differs from embedded source; use a fresh cache",
                ));
            }
        } else {
            fs::write(&path, source)?;
        }
    }
    Ok(root)
}
