use injectra_studio::{endpoint, server};
use serde_json::json;
use std::{
    io::{Read, Write},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

fn fixture(
    root: &std::path::Path,
    response: Option<String>,
) -> (
    std::path::PathBuf,
    std::path::PathBuf,
    std::thread::JoinHandle<()>,
    Arc<AtomicUsize>,
) {
    let workspace = root.join("workspace");
    std::fs::create_dir(&workspace).unwrap();
    let cache = root.join("cache");
    let lease = endpoint::bind(&cache, &workspace).unwrap();
    lease.listener.set_nonblocking(false).unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let received = count.clone();
    let thread = std::thread::spawn(move || {
        let (mut socket, _) = lease.listener.accept().unwrap();
        let mut data = [0u8; 8192];
        let read = socket.read(&mut data).unwrap();
        assert!(read > 0);
        received.fetch_add(1, Ordering::SeqCst);
        if let Some(response) = response {
            socket.write_all(response.as_bytes()).unwrap();
        }
        drop(socket);
        drop(lease);
    });
    (workspace, cache, thread, count)
}
#[test]
fn service_client_preserves_confirmed_error_certainty_and_status() {
    let temp = tempfile::tempdir().unwrap();
    let body=json!({"error":{"kind":"execution","message":"Executed fixture failure","certainty":"Executed"}}).to_string();
    let response = format!(
        "HTTP/1.1 422 Unprocessable Entity\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let (workspace, cache, thread, count) = fixture(temp.path(), Some(response));
    let error = server::client(&workspace, &cache, "dev", json!({})).unwrap_err();
    thread.join().unwrap();
    assert_eq!(error.status, 422);
    assert_eq!(error.certainty, "Executed");
    assert_eq!(count.load(Ordering::SeqCst), 1);
}
#[test]
fn lost_post_receipt_is_unknown_and_never_automatically_replayed() {
    let temp = tempfile::tempdir().unwrap();
    let (workspace, cache, thread, count) = fixture(temp.path(), None);
    let error = server::client(&workspace, &cache, "dev", json!({})).unwrap_err();
    thread.join().unwrap();
    assert_eq!(error.certainty, "Unknown");
    assert_eq!(count.load(Ordering::SeqCst), 1);
}
