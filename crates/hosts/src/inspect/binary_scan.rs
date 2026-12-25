use std::{fs::File, io::Read, path::Path};

pub(super) const ELECTRON_FUSE_V1: &[u8] = b"dL7pKGdnNz796PbbjQWNKmHXBZaB9tsX";
pub(super) const ELECTRON_FUSE_V2: &[u8] = b"AGbevlPCksUGKNL8TSn7wGmJEuJsXb2A";
pub(super) const HANDLE_SCOPE_SYMBOL: &[u8] = b"_ZN2v811HandleScopeC1EPNS_7IsolateE";
pub(super) const CHROMIUM_SWITCH_MARKER: &[u8] = b"remote-debugging-port";
pub(super) const CHROMIUM_PORT_FILE_MARKER: &[u8] = b"DevToolsActivePort";
pub(super) const CHROMIUM_PORT_FILE_MARKER_UTF16: &[u8] =
    b"D\0e\0v\0T\0o\0o\0l\0s\0A\0c\0t\0i\0v\0e\0P\0o\0r\0t\0";
pub(super) const WEBVIEW2_STATIC_MARKER_UTF16: &[u8] =
    b"E\0m\0b\0e\0d\0d\0e\0d\0B\0r\0o\0w\0s\0e\0r\0W\0e\0b\0V\0i\0e\0w\0";
pub(super) const WEBVIEW2_STATIC_MARKER_ASCII: &[u8] = b"EmbeddedBrowserWebView";
pub(super) const WEBVIEW2_CREATE_ENV_ASCII: &[u8] = b"CreateCoreWebView2EnvironmentWithOptions";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct ElectronFuseState {
    pub(super) found: bool,
    pub(super) node_cli_inspect: Option<bool>,
    pub(super) asar_integrity: Option<bool>,
    pub(super) only_load_asar: Option<bool>,
}

fn find_subslice_pos_bmh(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    let m = needle.len();
    if m == 0 {
        return Some(0);
    }
    if haystack.len() < m {
        return None;
    }
    let last = m - 1;
    let last_byte = needle[last];
    let mut shift = [m; 256];
    for (idx, &b) in needle[..last].iter().enumerate() {
        shift[usize::from(b)] = last - idx;
    }
    let mut i = 0usize;
    let limit = haystack.len() - m;
    while i <= limit {
        let end_byte = haystack[i + last];
        if end_byte == last_byte && &haystack[i..i + m] == needle {
            return Some(i);
        }
        i += shift[usize::from(end_byte)];
    }
    None
}

fn find_subslice_bmh(haystack: &[u8], needle: &[u8]) -> bool {
    find_subslice_pos_bmh(haystack, needle).is_some()
}

pub(super) fn scan_binary_markers(path: &Path, markers: &[&[u8]]) -> Vec<bool> {
    let mut found = vec![false; markers.len()];
    let Ok(mut file) = File::open(path) else {
        return found;
    };
    let overlap = markers.iter().map(|m| m.len()).max().unwrap_or(0);
    let chunk_size = 1024 * 1024;
    let mut buf = vec![0u8; chunk_size + overlap];
    let mut carry = 0usize;
    while let Ok(n) = file.read(&mut buf[carry..]) {
        if n == 0 {
            break;
        }
        let valid = carry + n;
        let window = &buf[..valid];
        for (idx, marker) in markers.iter().enumerate() {
            if !found[idx] && find_subslice_bmh(window, marker) {
                found[idx] = true;
            }
        }
        if found.iter().all(|&f| f) {
            break;
        }
        let keep = valid.min(overlap.saturating_sub(1));
        if keep > 0 {
            buf.copy_within(valid - keep..valid, 0);
        }
        carry = keep;
    }
    found
}

fn decode_fuse_flag(flags: &[u8], idx: usize) -> Option<bool> {
    match flags.get(idx).copied() {
        Some(b'1') => Some(true),
        Some(b'0') => Some(false),
        _ => None,
    }
}

/// Scan an Electron binary or framework for the Fuse v1/v2 sentinel and decode key v1 fuse bits:
/// `[sentinel 32B][version=1][length][fuse_0..fuse_N]` where index 3 is `EnableNodeCliInspectArguments`,
/// index 4 is `EnableEmbeddedAsarIntegrityValidation`, and index 5 is `OnlyLoadAppFromAsar`.
pub(super) fn scan_electron_fuses(path: &Path) -> ElectronFuseState {
    let mut state = ElectronFuseState::default();
    let Ok(mut file) = File::open(path) else {
        return state;
    };
    // Need enough tail overlap past the 32-byte sentinel to decode `[version][len][<=32 flags]`.
    let overlap = ELECTRON_FUSE_V1.len() + 36;
    let chunk_size = 1024 * 1024;
    let mut buf = vec![0u8; chunk_size + overlap];
    let mut carry = 0usize;
    while let Ok(n) = file.read(&mut buf[carry..]) {
        if n == 0 {
            break;
        }
        let valid = carry + n;
        let window = &buf[..valid];
        if let Some(pos) = find_subslice_pos_bmh(window, ELECTRON_FUSE_V1) {
            state.found = true;
            let after = pos + ELECTRON_FUSE_V1.len();
            if let (Some(&ver), Some(&len)) = (window.get(after), window.get(after + 1)) {
                let len = usize::from(len);
                if ver == 1
                    && (1..=32).contains(&len)
                    && let Some(flags) = window.get(after + 2..after + 2 + len)
                    && flags.iter().all(|&b| matches!(b, b'0' | b'1' | b'r'))
                {
                    state.node_cli_inspect = decode_fuse_flag(flags, 3);
                    state.asar_integrity = decode_fuse_flag(flags, 4);
                    state.only_load_asar = decode_fuse_flag(flags, 5);
                    return state;
                }
            }
        }
        if !state.found && find_subslice_bmh(window, ELECTRON_FUSE_V2) {
            state.found = true;
        }
        let keep = valid.min(overlap);
        if keep > 0 {
            buf.copy_within(valid - keep..valid, 0);
        }
        carry = keep;
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn decodes_electron_fuse_v1_wire_bits() {
        let dir = std::env::temp_dir().join(format!(
            "injectra-fuse-scan-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let bin = dir.join("electron.bin");
        let mut data = vec![0u8; 1024];
        data.extend_from_slice(ELECTRON_FUSE_V1);
        data.push(1); // version 1
        data.push(6); // 6 fuse flags
        // 0:RunAsNode=0, 1:Cookie=1, 2:NodeOptions=0, 3:NodeCliInspect=0, 4:AsarIntegrity=1, 5:OnlyLoadAsar=1
        data.extend_from_slice(b"010011");
        fs::write(&bin, &data).unwrap();

        let state = scan_electron_fuses(&bin);
        assert!(state.found);
        assert_eq!(state.node_cli_inspect, Some(false));
        assert_eq!(state.asar_integrity, Some(true));
        assert_eq!(state.only_load_asar, Some(true));
        let _ = fs::remove_dir_all(&dir);
    }
}
