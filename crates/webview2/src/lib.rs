//! Windows x64 WebView2 COM page adapter through dynamic IID_ICoreWebView2 discovery.
use injectra_core::{BackendId, Certainty, Error, ErrorKind, Result, TargetRef};
use injectra_frida::{HelperClient, HostPlatform};
use injectra_web::{PageRpc, RpcWebBackend, WebBackend, WebSession, WebTarget};
use serde_json::{Value, json};
use std::time::Duration;

const TARGETS_TIMEOUT: Duration = Duration::from_secs(25);
const EVALUATE_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone)]
struct Webview2Rpc {
    pid: u32,
    client: HelperClient,
}

impl PageRpc for Webview2Rpc {
    fn route_label(&self) -> &'static str {
        "WebView2"
    }

    fn validates_target_on_eval(&self) -> bool {
        true
    }

    fn fetch_targets(&self, _include_frames: bool) -> Result<Value> {
        self.client.invoke(
            json!({
                "schema": 1,
                "operation": "targets",
                "payload": { "pid": self.pid }
            }),
            TARGETS_TIMEOUT,
            Certainty::NotExecuted,
        )
    }

    fn evaluate_page(&self, target_key: &str, source: &str) -> Result<Value> {
        self.client.invoke(
            json!({
                "schema": 1,
                "operation": "evaluate",
                "payload": {
                    "pid": self.pid,
                    "target": target_key,
                    "source": source,
                }
            }),
            EVALUATE_TIMEOUT,
            Certainty::Unknown,
        )
    }
}

pub struct Webview2Backend {
    inner: RpcWebBackend<Webview2Rpc>,
}

impl Webview2Backend {
    pub fn new(pid: u32) -> Result<Self> {
        if pid == 0 {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "Target PID must be nonzero",
            ));
        }
        let client = HelperClient::new(
            HostPlatform::WindowsX64,
            "webview2_route.py",
            vec![
                (
                    "webview2_route.py",
                    include_str!("../helper/webview2_route.py"),
                ),
                ("win32_ui.js", include_str!("../helper/win32_ui.js")),
                (
                    "com_discovery.js",
                    include_str!("../helper/com_discovery.js"),
                ),
                ("com_exec.js", include_str!("../helper/com_exec.js")),
                (
                    "webview2_agent.js",
                    include_str!("../helper/webview2_agent.js"),
                ),
            ],
        )?;
        Ok(Self {
            inner: RpcWebBackend::new(Webview2Rpc { pid, client }),
        })
    }

    pub fn pid(&self) -> u32 {
        self.inner.rpc().pid
    }
}

impl WebBackend for Webview2Backend {
    fn id(&self) -> &BackendId {
        self.inner.id()
    }
    fn targets(&self) -> Result<Vec<WebTarget>> {
        self.inner.targets()
    }
    fn connect(&self, target: &TargetRef) -> Result<Box<dyn WebSession>> {
        self.inner.connect(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use injectra_core::Phase;
    use injectra_web::{PageContext, decode_targets};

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
            false,
        )
        .unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(
            decoded[0].reference,
            TargetRef::new(&id, "webview2:42:0x1000:abcd")
        );
        assert_eq!(decoded[0].context, PageContext::MainFrame);

        let missing = decode_targets(&id, json!([{"id": "x", "title": "y"}]), false).unwrap_err();
        assert_eq!(
            (missing.kind, missing.phase, missing.certainty),
            (ErrorKind::Protocol, Phase::Decode, Certainty::NotExecuted)
        );
        let non_array = decode_targets(&id, json!({}), false).unwrap_err();
        assert_eq!(
            (non_array.kind, non_array.phase, non_array.certainty),
            (ErrorKind::Protocol, Phase::Decode, Certainty::NotExecuted)
        );
    }
}
