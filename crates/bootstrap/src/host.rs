//! Dedicated-OS-thread ephemeral Bootstrap HTTP host (no background daemon, safe inside Tokio runtimes).
use crate::{BootstrapBackend, Broker, router};
use injectra_core::{Error, ErrorKind, Result};
use std::{
    net::{SocketAddr, TcpListener},
    sync::{Arc, atomic::AtomicBool, mpsc},
    thread::{self, JoinHandle},
    time::Duration,
};
use tokio::sync::oneshot;

/// Ephemeral in-process loopback HTTP bridge server hosted on a dedicated OS thread.
///
/// Owning its `current_thread` Tokio runtime on a separate OS thread avoids Tokio-in-Tokio
/// `Drop` panics when called inside CLI `with_shutdown_flag`, and `Drop` deterministically signals
/// `503 + Connection: close`, closes the TCP listener, and joins the thread before returning.
pub struct BootstrapHost {
    broker: Arc<Broker>,
    artifact_id: String,
    local_addr: SocketAddr,
    shutdown_tx: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl BootstrapHost {
    pub fn start(bind_addr: &str, artifact_id: &str, bridge_key: &str) -> Result<Self> {
        let listener = TcpListener::bind(bind_addr).map_err(|e| {
            Error::prepare(
                ErrorKind::Connection,
                format!("Bootstrap port conflict at {bind_addr}: {e}"),
            )
        })?;
        let local_addr = listener.local_addr()?;
        if !local_addr.ip().is_loopback() {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "Bootstrap listener must bind a loopback address",
            ));
        }
        listener.set_nonblocking(true)?;
        let broker = Arc::new(Broker::new());
        broker.register_artifact(artifact_id, bridge_key)?;

        let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
        let (started_tx, started_rx) = mpsc::channel::<std::result::Result<(), String>>();
        let server_broker = broker.clone();

        let thread = thread::Builder::new()
            .name("injectra-bootstrap-host".into())
            .spawn(move || {
                let rt = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(err) => {
                        let _ = started_tx.send(Err(err.to_string()));
                        return;
                    }
                };
                rt.block_on(async move {
                    let tokio_listener = match tokio::net::TcpListener::from_std(listener) {
                        Ok(l) => l,
                        Err(err) => {
                            let _ = started_tx.send(Err(err.to_string()));
                            return;
                        }
                    };
                    let _ = started_tx.send(Ok(()));
                    let _ = axum::serve(tokio_listener, router(server_broker))
                        .with_graceful_shutdown(async move {
                            let _ = shutdown_rx.await;
                        })
                        .await;
                });
                rt.shutdown_timeout(Duration::from_millis(500));
            })
            .map_err(|e| {
                Error::prepare(
                    ErrorKind::Io,
                    format!("Failed to spawn bootstrap host thread: {e}"),
                )
            })?;

        match started_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                broker,
                artifact_id: artifact_id.to_owned(),
                local_addr,
                shutdown_tx: Some(shutdown_tx),
                thread: Some(thread),
            }),
            Ok(Err(err)) => {
                let _ = thread.join();
                Err(Error::prepare(
                    ErrorKind::Connection,
                    format!("Bootstrap server initialization failed: {err}"),
                ))
            }
            Err(_) => {
                let _ = thread.join();
                Err(Error::prepare(
                    ErrorKind::Connection,
                    "Bootstrap server thread terminated during startup",
                ))
            }
        }
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    pub fn broker(&self) -> Arc<Broker> {
        self.broker.clone()
    }

    pub fn backend(&self) -> BootstrapBackend {
        BootstrapBackend::new(self.broker.clone())
    }

    pub fn wait_for_ready(&self, timeout: Duration, stop: &AtomicBool) -> bool {
        self.broker.wait_for_ready(timeout, stop)
    }
}

impl Drop for BootstrapHost {
    fn drop(&mut self) {
        self.broker.begin_shutdown();
        self.broker.unregister_artifact(&self.artifact_id);
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Hello, Page, Register, Report, auth};
    use std::{
        io::{Read, Write},
        net::TcpStream,
        time::Instant,
    };

    fn raw_http(addr: SocketAddr, req: &str) -> String {
        let mut s = TcpStream::connect(addr).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        s.write_all(req.as_bytes()).unwrap();
        let mut buf = Vec::new();
        let _ = s.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    }

    #[test]
    fn host_drops_cleanly_inside_current_thread_tokio_runtime() {
        let key = auth::random_token();
        let outer = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let _guard = outer.enter();
        let host = BootstrapHost::start("127.0.0.1:0", "art-tokio", &key).unwrap();
        let addr = host.local_addr();
        let resp = raw_http(
            addr,
            &format!(
                "GET /bridge/poll HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer nonexistent\r\nConnection: close\r\n\r\n",
                addr.port()
            ),
        );
        assert!(resp.starts_with("HTTP/1.1 401"), "got: {resp}");
        assert!(
            resp.to_ascii_lowercase().contains("connection: close"),
            "missing Connection: close: {resp}"
        );
        drop(host);
        // Port must be immediately rebindable after Drop returns.
        let rebound = TcpListener::bind(addr);
        assert!(
            rebound.is_ok(),
            "port remained bound after BootstrapHost drop"
        );
    }

    #[test]
    fn deterministic_public_id_is_stable_across_ephemeral_brokers_and_rotates_on_restart() {
        let key = auth::random_token();
        let instance_a = auth::random_token();
        let instance_b = auth::random_token();

        let connect_and_report = |broker: &Broker, instance: &str, pid: u32| -> String {
            broker.register_artifact("art-1", &key).unwrap();
            let client_nonce = auth::random_token();
            let ch = broker
                .challenge(Hello {
                    artifact: "art-1".into(),
                    instance: instance.into(),
                    pid,
                    client_nonce: client_nonce.clone(),
                })
                .unwrap();
            let client_proof = auth::proof(
                &key,
                "client",
                "art-1",
                instance,
                pid,
                &client_nonce,
                &ch.server_nonce,
            )
            .unwrap();
            let reg = broker
                .authenticate(Register {
                    challenge_id: ch.challenge_id,
                    client_proof,
                })
                .unwrap();
            broker
                .report(
                    &reg.session,
                    Report {
                        pages: vec![Page {
                            id: "1".into(),
                            generation: "gen-1".into(),
                            title: "Demo".into(),
                            url: "https://example.test/".into(),
                            ..Default::default()
                        }],
                        receipts: Vec::new(),
                        logs: Vec::new(),
                    },
                )
                .unwrap();
            broker.targets()[0].id.clone()
        };

        let b1 = Broker::new();
        let b2 = Broker::new();
        let id1 = connect_and_report(&b1, &instance_a, 4242);
        let id2 = connect_and_report(&b2, &instance_a, 4242);
        assert_eq!(
            id1, id2,
            "same (artifact, instance, pid) must yield stable public_id"
        );

        let b3 = Broker::new();
        let id3 = connect_and_report(&b3, &instance_b, 4242);
        assert_ne!(id1, id3, "restart (new instance) must rotate public_id");
    }

    #[test]
    fn begin_shutdown_immediately_wakes_inflight_poll_with_503() {
        let key = auth::random_token();
        let host = BootstrapHost::start("127.0.0.1:0", "art-503", &key).unwrap();
        let addr = host.local_addr();
        let instance = auth::random_token();
        let client_nonce = auth::random_token();
        let ch = host
            .broker()
            .challenge(Hello {
                artifact: "art-503".into(),
                instance: instance.clone(),
                pid: 99,
                client_nonce: client_nonce.clone(),
            })
            .unwrap();
        let client_proof = auth::proof(
            &key,
            "client",
            "art-503",
            &instance,
            99,
            &client_nonce,
            &ch.server_nonce,
        )
        .unwrap();
        let reg = host
            .broker()
            .authenticate(Register {
                challenge_id: ch.challenge_id,
                client_proof,
            })
            .unwrap();

        let session_token = reg.session.clone();
        let poll_thread = thread::spawn(move || {
            let t0 = Instant::now();
            let resp = raw_http(
                addr,
                &format!(
                    "GET /bridge/poll HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\nConnection: close\r\n\r\n",
                    addr.port(),
                    session_token
                ),
            );
            (t0.elapsed(), resp)
        });
        thread::sleep(Duration::from_millis(80));
        drop(host);

        let (elapsed, resp) = poll_thread.join().unwrap();
        assert!(
            elapsed < Duration::from_secs(2),
            "long poll should exit immediately on shutdown, took {elapsed:?}"
        );
        assert!(resp.starts_with("HTTP/1.1 503"), "got: {resp}");
        assert!(
            resp.to_ascii_lowercase().contains("connection: close"),
            "missing Connection: close: {resp}"
        );
    }
}
