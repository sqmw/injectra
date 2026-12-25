use injectra_core::BackendId;
use injectra_web::{PageContext, WebTarget};
use serde_json::Value;

pub(crate) fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn is_uuid_like(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 36
        && bytes[8] == b'-'
        && bytes[13] == b'-'
        && bytes[18] == b'-'
        && bytes[23] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, &b)| matches!(i, 8 | 13 | 18 | 23) || b.is_ascii_hexdigit())
}

pub(crate) fn top_level_public_id(
    contexts: &[Value],
    index: usize,
    raw_id: &str,
    url: &str,
) -> String {
    if !is_uuid_like(raw_id) {
        return raw_id.to_owned();
    }
    let occurrence = contexts[..index]
        .iter()
        .filter(|c| c.get("url").and_then(Value::as_str).unwrap_or_default() == url)
        .count();
    format!(
        "gecko-tab:{index}:{occurrence}:{:016x}",
        fnv1a64(url.as_bytes())
    )
}

pub(crate) fn resolve_bidi_context(contexts: &[Value], key: &str) -> Option<String> {
    if tree_contains_context(contexts, key) {
        return Some(key.to_owned());
    }
    let rest = key.strip_prefix("gecko-tab:")?;
    let mut parts = rest.split(':');
    let idx: usize = parts.next()?.parse().ok()?;
    let occ: usize = parts.next()?.parse().ok()?;
    let hash_hex = parts.next()?;
    if parts.next().is_some() || hash_hex.len() != 16 {
        return None;
    }
    let matching: Vec<(usize, &str)> = contexts
        .iter()
        .enumerate()
        .filter_map(|(i, node)| {
            let id = node.get("context").and_then(Value::as_str)?;
            let url = node.get("url").and_then(Value::as_str).unwrap_or_default();
            let h = format!("{:016x}", fnv1a64(url.as_bytes()));
            (h == hash_hex).then_some((i, id))
        })
        .collect();
    let &(matched_idx, raw_id) = matching.get(occ)?;
    if matched_idx == idx || (matching.len() == 1 && occ == 0) {
        Some(raw_id.to_owned())
    } else {
        None
    }
}

pub(crate) fn push_children(
    backend_id: &BackendId,
    parent_ctx_id: &str,
    children: &[Value],
    depth: u32,
    out: &mut Vec<WebTarget>,
) {
    for child in children {
        let Some(ctx_id) = child.get("context").and_then(Value::as_str) else {
            continue;
        };
        let url = child
            .get("url")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        out.push(WebTarget {
            reference: injectra_core::TargetRef::new(backend_id, ctx_id),
            title: url.clone(),
            url,
            context: PageContext::SubFrame {
                parent_id: parent_ctx_id.to_owned(),
                frame_id: ctx_id.to_owned(),
                depth,
                name: None,
            },
        });
        if let Some(grandchildren) = child.get("children").and_then(Value::as_array) {
            push_children(backend_id, ctx_id, grandchildren, depth + 1, out);
        }
    }
}

pub(crate) fn find_owning_top_level_context(
    contexts: &[Value],
    live_context: &str,
) -> Option<String> {
    for top in contexts {
        let Some(top_id) = top.get("context").and_then(Value::as_str) else {
            continue;
        };
        if top_id == live_context {
            return Some(top_id.to_owned());
        }
        if let Some(children) = top.get("children").and_then(Value::as_array)
            && tree_contains_context(children, live_context)
        {
            return Some(top_id.to_owned());
        }
    }
    None
}

pub(crate) fn tree_contains_context(contexts: &[Value], wanted: &str) -> bool {
    contexts.iter().any(|node| {
        if node.get("context").and_then(Value::as_str) == Some(wanted) {
            return true;
        }
        node.get("children")
            .and_then(Value::as_array)
            .is_some_and(|children| tree_contains_context(children, wanted))
    })
}
