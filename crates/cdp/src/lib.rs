//! Loopback CDP page adapter. No application names, payloads or native operations.
mod discovery;
mod session;
use injectra_core::{BackendId, Capability, Error, ErrorKind, Result, TargetRef};
use injectra_web::{
    PageContext, WEB_TARGETS_FRAMES, WEB_TARGETS_GUEST_VIEW, WebBackend, WebSession, WebTarget,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

const CDP_DISCOVERY_CAPS: &[Capability] = &[WEB_TARGETS_FRAMES, WEB_TARGETS_GUEST_VIEW];

struct FrameCollector<'a> {
    backend: &'a CdpBackend,
    attachable: &'a HashMap<String, discovery::Page>,
    visited_attachable: HashSet<String>,
    out: Vec<WebTarget>,
}

impl FrameCollector<'_> {
    fn collect_children(
        &mut self,
        owner: &discovery::Page,
        parent_target_key: &str,
        node: &Value,
        depth: u32,
    ) {
        let Some(children) = node.get("childFrames").and_then(Value::as_array) else {
            return;
        };
        for child in children {
            let Some(frame) = child.get("frame") else {
                continue;
            };
            let Some(frame_id) = frame.get("id").and_then(Value::as_str) else {
                continue;
            };
            let name = frame
                .get("name")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let url = frame
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();

            if let Some(oopif) = self.attachable.get(frame_id).cloned() {
                self.visited_attachable.insert(oopif.id.clone());
                let title = if oopif.title.is_empty() {
                    name.clone().unwrap_or_else(|| oopif.url.clone())
                } else {
                    oopif.title.clone()
                };
                let context = if oopif.kind == "webview" {
                    PageContext::GuestView {
                        parent_id: oopif
                            .parent_id
                            .clone()
                            .or_else(|| Some(parent_target_key.to_owned())),
                        guest_type: "webview".into(),
                    }
                } else {
                    PageContext::SubFrame {
                        parent_id: parent_target_key.to_owned(),
                        frame_id: frame_id.to_owned(),
                        depth,
                        name,
                    }
                };
                self.out.push(WebTarget {
                    reference: TargetRef::new(&self.backend.id, oopif.id.clone()),
                    title,
                    url: if oopif.url.is_empty() {
                        url
                    } else {
                        oopif.url.clone()
                    },
                    context,
                });
                if let Some(socket) = oopif.web_socket_debugger_url.as_deref()
                    && let Ok(mut sub_sess) = session::CdpSession::connect(
                        socket,
                        self.backend.port,
                        TargetRef::new(&self.backend.id, oopif.id.clone()),
                    )
                    && let Ok(sub_tree) = sub_sess.frame_tree()
                    && let Some(sub_root) = sub_tree.get("frameTree")
                {
                    self.collect_children(&oopif, &oopif.id, sub_root, depth + 1);
                }
            } else {
                // Skip empty / `about:blank` placeholder frames (such as a `<webview>`'s outer shadow iframe).
                if url.is_empty() || url == "about:blank" {
                    self.collect_children(owner, parent_target_key, child, depth);
                    continue;
                }
                let target_key = format!("{}#frame:{frame_id}", owner.id);
                let title = name.clone().unwrap_or_else(|| url.clone());
                self.out.push(WebTarget {
                    reference: TargetRef::new(&self.backend.id, target_key.clone()),
                    title,
                    url,
                    context: PageContext::SubFrame {
                        parent_id: parent_target_key.to_owned(),
                        frame_id: frame_id.to_owned(),
                        depth,
                        name,
                    },
                });
                self.collect_children(owner, &target_key, child, depth + 1);
            }
        }
    }
}

pub struct CdpBackend {
    port: u16,
    id: BackendId,
}
impl CdpBackend {
    pub fn new(port: u16) -> Result<Self> {
        if port == 0 {
            return Err("debugging port must be nonzero".into());
        }
        Ok(Self {
            port,
            id: BackendId::fresh(),
        })
    }
}
impl WebBackend for CdpBackend {
    fn id(&self) -> &BackendId {
        &self.id
    }
    fn discovery_capabilities(&self) -> &[Capability] {
        CDP_DISCOVERY_CAPS
    }
    fn targets(&self) -> Result<Vec<WebTarget>> {
        Ok(discovery::discover(self.port)?
            .into_iter()
            .map(|p| p.target(&self.id))
            .collect())
    }
    fn targets_with_frames(&self) -> Result<Vec<WebTarget>> {
        let pages = discovery::discover_attachable(self.port)?;
        let attachable_map: HashMap<String, discovery::Page> =
            pages.iter().map(|p| (p.id.clone(), p.clone())).collect();
        let mut ordered = Vec::new();
        for kind in ["page", "webview", "iframe"] {
            ordered.extend(pages.iter().filter(|p| p.kind == kind).cloned());
        }
        let mut collector = FrameCollector {
            backend: self,
            attachable: &attachable_map,
            visited_attachable: HashSet::new(),
            out: Vec::new(),
        };
        for page in ordered {
            if !collector.visited_attachable.insert(page.id.clone()) {
                continue;
            }
            let context = match page.kind.as_str() {
                "webview" => PageContext::GuestView {
                    parent_id: page.parent_id.clone(),
                    guest_type: "webview".into(),
                },
                "iframe" => PageContext::SubFrame {
                    parent_id: page.parent_id.clone().unwrap_or_default(),
                    frame_id: page.id.clone(),
                    depth: 1,
                    name: None,
                },
                _ => PageContext::MainFrame,
            };
            collector
                .out
                .push(page.target_with_context(&self.id, context));
            if let Some(socket) = page.web_socket_debugger_url.as_deref()
                && let Ok(mut sess) = session::CdpSession::connect(
                    socket,
                    self.port,
                    TargetRef::new(&self.id, page.id.clone()),
                )
                && let Ok(tree) = sess.frame_tree()
                && let Some(root) = tree.get("frameTree")
            {
                collector.collect_children(&page, &page.id, root, 1);
            }
        }
        Ok(collector.out)
    }
    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        target.ensure_backend(&self.id)?;
        let (owner_id, frame_id) = match target.key().split_once("#frame:") {
            Some((owner, frame)) => {
                if owner.is_empty() || frame.is_empty() {
                    return Err(Error::prepare(
                        ErrorKind::InvalidInput,
                        "malformed subframe target identifier",
                    ));
                }
                (owner, Some(frame.to_owned()))
            }
            None => (target.key(), None),
        };
        let pages = discovery::discover_attachable(self.port)?;
        let matches: Vec<_> = pages.iter().filter(|p| p.id == owner_id).collect();
        if matches.len() != 1 {
            return Err(Error::prepare(
                ErrorKind::TargetNotFound,
                "target must match exactly one debuggable page; run targets again",
            ));
        }
        let socket = matches[0]
            .web_socket_debugger_url
            .as_deref()
            .ok_or("target has no debugger endpoint")?;
        let mut sess = session::CdpSession::connect_with_frame(
            socket,
            self.port,
            target.clone(),
            frame_id.clone(),
        )?;
        if let Some(ref fid) = frame_id {
            sess.validate_frame_present(fid)?;
        }
        Ok(Box::new(sess))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn frame_collector_preserves_webview_as_guest_view_and_skips_about_blank_placeholders() {
        let backend = CdpBackend::new(9222).expect("nonzero port");
        let owner = discovery::Page {
            id: "page-1".into(),
            title: "Host".into(),
            url: "file:///host.html".into(),
            kind: "page".into(),
            parent_id: None,
            web_socket_debugger_url: None,
        };
        let webview = discovery::Page {
            id: "wv-1".into(),
            title: "Guest".into(),
            url: "http://127.0.0.1:4100/webview-guest".into(),
            kind: "webview".into(),
            parent_id: None,
            web_socket_debugger_url: None,
        };
        let oopif = discovery::Page {
            id: "oop-1".into(),
            title: "Cross Origin".into(),
            url: "http://127.0.0.1:4100/subframe".into(),
            kind: "iframe".into(),
            parent_id: None,
            web_socket_debugger_url: None,
        };
        let mut attachable = HashMap::new();
        attachable.insert(webview.id.clone(), webview);
        attachable.insert(oopif.id.clone(), oopif);

        let tree = json!({
            "frame": { "id": "page-1", "url": "file:///host.html" },
            "childFrames": [
                {
                    "frame": { "id": "shadow-placeholder", "url": "about:blank" },
                    "childFrames": [
                        {
                            "frame": { "id": "wv-1", "url": "http://127.0.0.1:4100/webview-guest" }
                        }
                    ]
                },
                {
                    "frame": { "id": "empty-placeholder", "url": "" }
                },
                {
                    "frame": { "id": "same-proc-sub", "name": "panel", "url": "file:///panel.html" }
                },
                {
                    "frame": { "id": "oop-1", "name": "xorigin", "url": "http://127.0.0.1:4100/subframe" }
                }
            ]
        });

        let mut collector = FrameCollector {
            backend: &backend,
            attachable: &attachable,
            visited_attachable: HashSet::new(),
            out: Vec::new(),
        };
        collector.collect_children(&owner, &owner.id, &tree, 1);

        assert_eq!(collector.out.len(), 3);
        assert_eq!(collector.out[0].reference.key(), "wv-1");
        assert_eq!(
            collector.out[0].context,
            PageContext::GuestView {
                parent_id: Some("page-1".into()),
                guest_type: "webview".into(),
            }
        );
        assert!(collector.visited_attachable.contains("wv-1"));

        assert_eq!(
            collector.out[1].reference.key(),
            "page-1#frame:same-proc-sub"
        );
        assert_eq!(
            collector.out[1].context,
            PageContext::SubFrame {
                parent_id: "page-1".into(),
                frame_id: "same-proc-sub".into(),
                depth: 1,
                name: Some("panel".into()),
            }
        );

        assert_eq!(collector.out[2].reference.key(), "oop-1");
        assert_eq!(
            collector.out[2].context,
            PageContext::SubFrame {
                parent_id: "page-1".into(),
                frame_id: "oop-1".into(),
                depth: 1,
                name: Some("xorigin".into()),
            }
        );
    }
}
