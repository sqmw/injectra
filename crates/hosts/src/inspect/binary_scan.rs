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

fn find_subslice_bmh(haystack: &[u8], needle: &[u8]) -> bool {
    let m = needle.len();
    if m == 0 {
        return true;
    }
    if haystack.len() < m {
        return false;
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
            return true;
        }
        i += shift[usize::from(end_byte)];
    }
    false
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
