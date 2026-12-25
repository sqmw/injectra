use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_common::RunningProcess;
use std::path::PathBuf;

#[cfg_attr(not(windows), allow(dead_code))]
fn parse_running_processes_json(raw: &str) -> Result<Vec<RunningProcess>> {
    let trimmed = raw.trim().trim_start_matches('\u{feff}');
    if trimmed.is_empty() || trimmed == "null" {
        return Ok(Vec::new());
    }
    let val: serde_json::Value = serde_json::from_str(trimmed).map_err(|e| {
        Error::prepare(
            ErrorKind::Protocol,
            format!("Failed to parse process enumeration JSON: {e}"),
        )
    })?;
    let items: Vec<&serde_json::Value> = if let Some(arr) = val.as_array() {
        arr.iter().collect()
    } else if val.is_object() {
        vec![&val]
    } else {
        Vec::new()
    };
    let mut out = Vec::new();
    for item in items {
        let Some(pid) = item.get("ProcessId").and_then(|v| v.as_u64()) else {
            continue;
        };
        let Some(pid) = u32::try_from(pid).ok().filter(|&p| p > 0) else {
            continue;
        };
        let Some(exe) = item.get("ExecutablePath").and_then(|v| v.as_str()) else {
            continue;
        };
        if exe.is_empty() {
            continue;
        }
        let parent_pid = item
            .get("ParentProcessId")
            .and_then(|v| v.as_u64())
            .and_then(|p| u32::try_from(p).ok());
        let command_line = item
            .get("CommandLine")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_owned();
        out.push(RunningProcess {
            pid,
            parent_pid,
            executable: PathBuf::from(exe),
            command_line,
        });
    }
    Ok(out)
}

#[cfg_attr(not(windows), allow(dead_code))]
fn parse_process_modules_json(raw: &str) -> Vec<PathBuf> {
    let trimmed = raw.trim().trim_start_matches('\u{feff}');
    if trimmed.is_empty() || trimmed == "null" {
        return Vec::new();
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        return Vec::new();
    };
    match val {
        serde_json::Value::Array(arr) => arr
            .into_iter()
            .filter_map(|v| v.as_str().filter(|s| !s.is_empty()).map(PathBuf::from))
            .collect(),
        serde_json::Value::String(s) if !s.is_empty() => vec![PathBuf::from(s)],
        _ => Vec::new(),
    }
}

pub fn list_running_processes() -> Result<Vec<RunningProcess>> {
    #[cfg(windows)]
    {
        let output = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8;$items=@(Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath } | Select-Object ProcessId,ParentProcessId,ExecutablePath,CommandLine);$items | ConvertTo-Json -Compress",
            ])
            .output()
            .map_err(|e| Error::prepare(ErrorKind::Connection, format!("Failed to invoke powershell.exe: {e}")))?;
        if !output.status.success() {
            return Err(Error::prepare(
                ErrorKind::Connection,
                format!(
                    "Windows process enumeration failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            ));
        }
        parse_running_processes_json(&String::from_utf8_lossy(&output.stdout))
    }
    #[cfg(not(windows))]
    {
        Err(Error::prepare(
            ErrorKind::Unsupported,
            "Windows process enumeration requires a Windows host",
        ))
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn parse_windows_loopback_ports(raw: &str) -> Vec<u16> {
    let mut ports = Vec::new();
    let trimmed = raw.trim().trim_start_matches('\u{feff}');
    if trimmed.is_empty() || trimmed == "null" {
        return ports;
    }
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
        let items: Vec<&serde_json::Value> = if let Some(arr) = val.as_array() {
            arr.iter().collect()
        } else if val.is_object() {
            vec![&val]
        } else {
            Vec::new()
        };
        for item in items {
            let addr = item
                .get("LocalAddress")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            if !matches!(addr, "127.0.0.1" | "::1" | "0.0.0.0" | "::") {
                continue;
            }
            if let Some(port) = item
                .get("LocalPort")
                .and_then(|v| v.as_u64())
                .and_then(|p| u16::try_from(p).ok())
                .filter(|&p| p > 0)
                && !ports.contains(&port)
            {
                ports.push(port);
            }
        }
        ports.sort_unstable();
        return ports;
    }
    // Fallback parser for `netstat -ano -p tcp` lines: `TCP 127.0.0.1:9222 0.0.0.0:0 LISTENING 1234`
    for line in trimmed.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 4
            && parts[0].eq_ignore_ascii_case("TCP")
            && parts[3].eq_ignore_ascii_case("LISTENING")
            && let Some((host, port_str)) = parts[1].rsplit_once(':')
            && matches!(host, "127.0.0.1" | "[::1]" | "0.0.0.0" | "[::]")
            && let Ok(port) = port_str.parse::<u16>()
            && port > 0
            && !ports.contains(&port)
        {
            ports.push(port);
        }
    }
    ports.sort_unstable();
    ports
}

pub fn list_process_listening_loopback_ports(_pid: u32) -> Vec<u16> {
    #[cfg(windows)]
    {
        let script = format!(
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8;try{{@(Get-NetTCPConnection -OwningProcess {_pid} -State Listen -ErrorAction Stop | Select-Object LocalAddress,LocalPort) | ConvertTo-Json -Compress}}catch{{'[]'}}"
        );
        if let Ok(output) = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .output()
            && output.status.success()
        {
            return parse_windows_loopback_ports(&String::from_utf8_lossy(&output.stdout));
        }
        Vec::new()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

pub fn list_process_modules(_pid: u32) -> Result<Vec<PathBuf>> {
    #[cfg(windows)]
    {
        let script = format!(
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8;try{{@((Get-Process -Id {_pid} -ErrorAction Stop).Modules | ForEach-Object {{ $_.FileName }}) | ConvertTo-Json -Compress}}catch{{'[]'}}"
        );
        let output = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .output()
            .map_err(|e| {
                Error::prepare(
                    ErrorKind::Connection,
                    format!("Failed to query process modules: {e}"),
                )
            })?;
        if !output.status.success() {
            return Ok(Vec::new());
        }
        Ok(parse_process_modules_json(&String::from_utf8_lossy(
            &output.stdout,
        )))
    }
    #[cfg(not(windows))]
    {
        Err(Error::prepare(
            ErrorKind::Unsupported,
            "Windows module enumeration requires a Windows host",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_process_and_module_json_arrays_and_singletons() {
        let arr = r#"[{"ProcessId":1234,"ParentProcessId":100,"ExecutablePath":"D:\\exe\\QQ\\QQ.exe","CommandLine":"\"D:\\exe\\QQ\\QQ.exe\" --flag"}]"#;
        let parsed = parse_running_processes_json(arr).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].pid, 1234);
        assert_eq!(parsed[0].parent_pid, Some(100));
        assert_eq!(parsed[0].executable, PathBuf::from(r"D:\exe\QQ\QQ.exe"));

        let single = "\u{feff}{\"ProcessId\":42,\"ParentProcessId\":1,\"ExecutablePath\":\"C:\\\\App\\\\app.exe\",\"CommandLine\":null}";
        let parsed_single = parse_running_processes_json(single).unwrap();
        assert_eq!(parsed_single.len(), 1);
        assert_eq!(parsed_single[0].pid, 42);
        assert_eq!(parsed_single[0].command_line, "");

        let mods = parse_process_modules_json(
            r#"["D:\\exe\\QQ\\QQ.exe","D:\\exe\\QQ\\versions\\9.9.37\\QQNT.dll"]"#,
        );
        assert_eq!(mods.len(), 2);
        assert!(parse_process_modules_json("null").is_empty());

        let ports_json = r#"[{"LocalAddress":"127.0.0.1","LocalPort":9222},{"LocalAddress":"::1","LocalPort":9333},{"LocalAddress":"10.0.0.2","LocalPort":8080}]"#;
        assert_eq!(parse_windows_loopback_ports(ports_json), vec![9222, 9333]);
        let netstat = "  TCP    127.0.0.1:9444    0.0.0.0:0    LISTENING    4242\n  TCP    192.168.1.2:80    0.0.0.0:0    LISTENING    4242\n";
        assert_eq!(parse_windows_loopback_ports(netstat), vec![9444]);
    }
}
