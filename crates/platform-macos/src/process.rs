use injectra_core::{Error, ErrorKind, Result};
use injectra_platform_common::RunningProcess;
use std::{collections::HashMap, path::PathBuf, process::Command};

fn parse_ps_comm_output(raw: &str) -> Vec<(u32, Option<u32>, PathBuf)> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let Some((pid_str, rest)) = trimmed.split_once(char::is_whitespace) else {
            continue;
        };
        let Ok(pid) = pid_str.parse::<u32>() else {
            continue;
        };
        let rest = rest.trim_start();
        let Some((ppid_str, comm)) = rest.split_once(char::is_whitespace) else {
            continue;
        };
        let ppid = ppid_str.parse::<u32>().ok();
        let exe = comm.trim();
        if !exe.is_empty() {
            out.push((pid, ppid, PathBuf::from(exe)));
        }
    }
    out
}

fn parse_ps_args_output(raw: &str) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let Some((pid_str, args)) = trimmed.split_once(char::is_whitespace) else {
            continue;
        };
        if let Ok(pid) = pid_str.parse::<u32>() {
            map.insert(pid, args.trim_start().to_owned());
        }
    }
    map
}

fn parse_lsof_names(raw: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for line in raw.lines() {
        if let Some(path) = line.strip_prefix('n')
            && path.starts_with('/')
        {
            let pb = PathBuf::from(path);
            if !out.iter().any(|existing| existing == &pb) {
                out.push(pb);
            }
        }
    }
    out
}

pub fn list_running_processes() -> Result<Vec<RunningProcess>> {
    if !cfg!(target_os = "macos") {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "macOS process enumeration supports macOS only",
        ));
    }
    let comm_out = Command::new("/bin/ps")
        .args(["-axo", "pid=,ppid=,comm="])
        .output()?;
    let args_out = Command::new("/bin/ps")
        .args(["-axo", "pid=,args="])
        .output()?;
    if !comm_out.status.success() {
        return Err(Error::prepare(
            ErrorKind::Connection,
            format!(
                "macOS ps enumeration failed: {}",
                String::from_utf8_lossy(&comm_out.stderr).trim()
            ),
        ));
    }
    let args_map = parse_ps_args_output(&String::from_utf8_lossy(&args_out.stdout));
    let mut processes = Vec::new();
    for (pid, parent_pid, executable) in
        parse_ps_comm_output(&String::from_utf8_lossy(&comm_out.stdout))
    {
        let command_line = args_map
            .get(&pid)
            .cloned()
            .unwrap_or_else(|| executable.to_string_lossy().into_owned());
        processes.push(RunningProcess {
            pid,
            parent_pid,
            executable,
            command_line,
        });
    }
    Ok(processes)
}

pub fn list_process_mapped_files_result(pid: u32) -> Result<Vec<PathBuf>> {
    if !cfg!(target_os = "macos") {
        return Err(Error::prepare(
            ErrorKind::Unsupported,
            "macOS mapped file enumeration supports macOS only",
        ));
    }
    let output = Command::new("/usr/sbin/lsof")
        .args(["-Fn", "-p", &pid.to_string()])
        .output()?;
    if !output.status.success() {
        return Ok(Vec::new());
    }
    Ok(parse_lsof_names(&String::from_utf8_lossy(&output.stdout)))
}

fn parse_lsof_loopback_ports(raw: &str) -> Vec<u16> {
    let mut ports = Vec::new();
    for line in raw.lines() {
        let Some(name) = line.strip_prefix('n') else {
            continue;
        };
        let Some((host, port_str)) = name.rsplit_once(':') else {
            continue;
        };
        let is_loopback = matches!(host, "127.0.0.1" | "[::1]" | "localhost" | "*");
        if !is_loopback {
            continue;
        }
        if let Ok(port) = port_str.trim().parse::<u16>()
            && port > 0
            && !ports.contains(&port)
        {
            ports.push(port);
        }
    }
    ports.sort_unstable();
    ports
}

pub fn list_process_listening_loopback_ports(pid: u32) -> Vec<u16> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    let Ok(output) = Command::new("/usr/sbin/lsof")
        .args([
            "-nP",
            "-a",
            "-iTCP",
            "-sTCP:LISTEN",
            "-Fn",
            "-p",
            &pid.to_string(),
        ])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    parse_lsof_loopback_ports(&String::from_utf8_lossy(&output.stdout))
}

pub fn list_process_mapped_files(pid: u32) -> Vec<PathBuf> {
    list_process_mapped_files_result(pid).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ps_comm_args_and_lsof_paths() {
        let comm = "  123     1 /Applications/My App.app/Contents/MacOS/My App\n  456   123 /Applications/My App.app/Contents/Frameworks/My App Helper (Renderer).app/Contents/MacOS/My App Helper (Renderer)\n";
        let args = "  123 /Applications/My App.app/Contents/MacOS/My App --remote-debugging-port=9222\n  456 /Applications/My App.app/Contents/Frameworks/My App Helper (Renderer).app/Contents/MacOS/My App Helper (Renderer) --type=renderer\n";
        let comms = parse_ps_comm_output(comm);
        let arg_map = parse_ps_args_output(args);
        assert_eq!(comms.len(), 2);
        assert_eq!(comms[0].0, 123);
        assert_eq!(comms[0].1, Some(1));
        assert_eq!(
            comms[0].2,
            PathBuf::from("/Applications/My App.app/Contents/MacOS/My App")
        );
        assert!(arg_map[&123].contains("--remote-debugging-port=9222"));

        let lsof = "p123\nfcwd\nn/tmp\nftxt\nn/Applications/My App.app/Contents/Frameworks/Electron Framework.framework/Electron Framework\n";
        let mapped = parse_lsof_names(lsof);
        assert_eq!(mapped.len(), 2);
        assert!(mapped[1].to_string_lossy().contains("Electron Framework"));

        let listen =
            "p123\nf8\nn127.0.0.1:9222\nf9\nn[::1]:9333\nf10\nn192.168.1.5:8080\nf11\nn*:9444\n";
        assert_eq!(parse_lsof_loopback_ports(listen), vec![9222, 9333, 9444]);
    }
}
