//! Windows x64 WebView2 COM page adapter through dynamic IID_ICoreWebView2 discovery.
use injectra_core::{BackendId, Certainty, Error, ErrorKind, Phase, Result, TargetRef};
use injectra_frida::{ensure_windows_x64_supported, invoke_windows_x64_helper};
use injectra_web::{PAGE_EVALUATE, PageContext, WebBackend, WebSession, WebTarget};
use serde_json::{Value, json};
use std::time::Duration;

const RESOURCES: &[(&str, &str)] = &[
    (
        "webview2_route.py",
        include_str!("../helper/webview2_route.py"),
    ),
    (
        "webview2_agent.js",
        include_str!("../helper/webview2_agent.js"),
    ),
];
const TARGETS_TIMEOUT: Duration = Duration::from_secs(25);
const EVALUATE_TIMEOUT: Duration = Duration::from_secs(30);

pub struct Webview2Backend {
    id: BackendId,
    pid: u32,
}

impl Webview2Backend {
    pub fn new(pid: u32) -> Result<Self> {
        if pid == 0 {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "Target PID must be nonzero",
            ));
        }
        ensure_windows_x64_supported()?;
        Ok(Self {
            id: BackendId::fresh(),
            pid,
        })
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }
}

fn decode_targets(backend_id: &BackendId, value: Value) -> Result<Vec<WebTarget>> {
    let decode_err = |msg: &str| {
        Error::new(
            ErrorKind::Protocol,
            Phase::Decode,
            Certainty::NotExecuted,
            msg,
        )
    };
    let items = value
        .as_array()
        .ok_or_else(|| decode_err("Invalid WebView2 target list returned by helper"))?;
    items
        .iter()
        .map(|entry| {
            let id = entry["id"]
                .as_str()
                .ok_or_else(|| decode_err("Missing WebView2 target id"))?;
            let title = entry["title"]
                .as_str()
                .ok_or_else(|| decode_err("Missing WebView2 target title"))?;
            let url = entry["url"]
                .as_str()
                .ok_or_else(|| decode_err("Missing WebView2 target url"))?;
            Ok(WebTarget {
                reference: TargetRef::new(backend_id, id),
                title: title.into(),
                url: url.into(),
                context: PageContext::MainFrame,
            })
        })
        .collect()
}

impl WebBackend for Webview2Backend {
    fn id(&self) -> &BackendId {
        &self.id
    }

    fn targets(&self) -> Result<Vec<WebTarget>> {
        let value = invoke_windows_x64_helper(
            RESOURCES,
            "webview2_route.py",
            json!({
                "schema": 1,
                "operation": "targets",
                "payload": { "pid": self.pid }
            }),
            TARGETS_TIMEOUT,
            Certainty::NotExecuted,
        )?;
        decode_targets(&self.id, value)
    }

    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        target.ensure_backend(&self.id)?;
        if !self.targets()?.iter().any(|page| &page.reference == target) {
            return Err(Error::prepare(
                ErrorKind::TargetNotFound,
                "target must match one current WebView2 page; run targets again",
            ));
        }
        Ok(Box::new(Webview2Session {
            target: target.clone(),
            pid: self.pid,
        }))
    }
}

struct Webview2Session {
    target: TargetRef,
    pid: u32,
}

impl WebSession for Webview2Session {
    fn target(&self) -> &TargetRef {
        &self.target
    }

    fn capabilities(&self) -> &[injectra_core::Capability] {
        &[PAGE_EVALUATE]
    }

    fn evaluate_page(&mut self, source: &str) -> Result<Value> {
        invoke_windows_x64_helper(
            RESOURCES,
            "webview2_route.py",
            json!({
                "schema": 1,
                "operation": "evaluate",
                "payload": {
                    "pid": self.pid,
                    "target": self.target.key(),
                    "source": source,
                }
            }),
            EVALUATE_TIMEOUT,
            Certainty::Unknown,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_pid_and_reports_host_platform_gate() {
        let zero = Webview2Backend::new(0);
        assert!(zero.is_err());
        let err = zero.err().unwrap();
        assert_eq!(
            (err.kind, err.certainty),
            (ErrorKind::InvalidInput, Certainty::NotExecuted)
        );

        let nonzero = Webview2Backend::new(1234);
        if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            assert_eq!(nonzero.unwrap().pid(), 1234);
        } else {
            let err = nonzero.err().unwrap();
            assert_eq!(
                (err.kind, err.certainty),
                (ErrorKind::Unsupported, Certainty::NotExecuted)
            );
        }
    }

    #[test]
    fn decodes_valid_targets_and_rejects_malformed_entries() {
        let id = BackendId::fresh();
        let decoded = decode_targets(
            &id,
            json!([
                {
                    "id": "webview2:42:0x1000:abcd",
                    "title": "Main",
                    "url": "https://example.test/"
                }
            ]),
        )
        .unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(
            decoded[0].reference,
            TargetRef::new(&id, "webview2:42:0x1000:abcd")
        );
        assert_eq!(decoded[0].context, PageContext::MainFrame);

        let missing = decode_targets(&id, json!([{"id": "x", "title": "y"}])).unwrap_err();
        assert_eq!(
            (missing.kind, missing.phase, missing.certainty),
            (ErrorKind::Protocol, Phase::Decode, Certainty::NotExecuted)
        );
        let non_array = decode_targets(&id, json!({})).unwrap_err();
        assert_eq!(
            (non_array.kind, non_array.phase, non_array.certainty),
            (ErrorKind::Protocol, Phase::Decode, Certainty::NotExecuted)
        );
    }
}
