//! Static files only: no executable is invoked.
use injectra_core::{Certainty, ErrorKind};
use injectra_hosts::{AcquisitionSpec, DataDirPolicy, FingerprintStatus, HostRecipe};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

struct Sample(PathBuf);
impl Sample {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "injectra-fingerprint-{label}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("Sample.exe"), b"MZ-stub").unwrap();
        Self(dir)
    }
    fn electron(label: &str) -> Self {
        let sample = Self::new(label);
        let app = sample.0.join("resources/app");
        fs::create_dir_all(&app).unwrap();
        fs::write(app.join("package.json"), br#"{"main":"main.js" }"#).unwrap();
        fs::write(app.join("main.js"), b"// original").unwrap();
        sample
    }
    fn compile(&self) -> HostRecipe {
        HostRecipe::compile(
            &self.0,
            AcquisitionSpec::LoopbackCdp {
                data_policy: DataDirPolicy::IsolatedSandbox { dir: None },
                extra_args: vec![],
                extra_env: std::collections::BTreeMap::new(),
                executable_override: None,
                wait_ms: 5000,
            },
        )
        .unwrap()
    }
}
impl Drop for Sample {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stale(recipe: &HostRecipe) {
    let e = recipe.verify(None).unwrap_err();
    assert_eq!(
        (e.kind, e.certainty),
        (ErrorKind::RecipeStale, Certainty::NotExecuted)
    );
}
fn renew(recipe: &HostRecipe) -> HostRecipe {
    let result = recipe.verify(None).unwrap();
    assert_eq!(result.status, FingerprintStatus::Renewed);
    assert!(result.scanned_full_host);
    result.updated_recipe.unwrap()
}
fn fast(recipe: &HostRecipe) {
    let result = recipe.verify(None).unwrap();
    assert_eq!(result.status, FingerprintStatus::FastHit);
    assert!(!result.scanned_full_host);
}
fn set_time(path: &Path, time: SystemTime) {
    fs::OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(time)
        .unwrap();
}

#[test]
fn same_length_same_time_manifest_and_unpacked_entry_are_checked() {
    let sample = Sample::electron("manifest");
    let dir = sample.0.join("resources/app");
    let manifest = dir.join("package.json");
    let time = UNIX_EPOCH + std::time::Duration::from_secs(1700000000);
    set_time(&manifest, time);
    let recipe = sample.compile();
    fast(&recipe);
    fs::write(dir.join("main.js"), b"// new business text").unwrap();
    fast(&recipe);
    fs::write(dir.join("main.jsc"), [0, 1, 2]).unwrap();
    let previous = fs::metadata(&manifest).unwrap();
    fs::write(&manifest, br#"{"main":"main.jsc"}"#).unwrap();
    set_time(&manifest, time);
    let current = fs::metadata(&manifest).unwrap();
    assert_eq!(previous.len(), current.len());
    assert_eq!(previous.modified().unwrap(), current.modified().unwrap());
    stale(&recipe);
}
#[test]
fn adding_or_losing_an_archive_is_detected_without_changing_the_launcher() {
    let sample = Sample::electron("layout");
    let before = sample.compile();
    let archive = sample.0.join("resources/app.asar");
    fs::write(&archive, b"fixture").unwrap();
    stale(&before);
    let ambiguous = sample.compile();
    fs::remove_file(&archive).unwrap();
    stale(&ambiguous);
    fast(&before);
}
#[test]
fn selected_components_change_even_when_the_old_version_remains() {
    let sample = Sample::new("component");
    let add = |name: &str| {
        let path = sample.0.join(name);
        fs::create_dir(&path).unwrap();
        fs::write(path.join("libcef.dll"), b"MZ-test").unwrap();
    };
    add("1.2.0");
    let before = sample.compile();
    fast(&before);
    add("1.3.0");
    let after = renew(&before);
    assert!(sample.0.join("1.2.0/libcef.dll").is_file());
    fast(&after);
    fs::write(sample.0.join("1.3.0/libcef.dll"), b"MZ-updated").unwrap();
    fast(&renew(&after));
}

#[test]
fn legacy_read_is_nonmutating_and_write_renewal_preserves_input() {
    let sample = Sample::electron("legacy");
    let path = sample.0.join("v1.json");
    let mut old = serde_json::to_value(sample.compile()).unwrap();
    old["exe_digest"]
        .as_object_mut()
        .unwrap()
        .remove("companions")
        .unwrap();
    let bytes = serde_json::to_vec(&old).unwrap();
    fs::write(&path, &bytes).unwrap();
    let legacy = HostRecipe::load(&path).unwrap();
    let updated = renew(&legacy);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    legacy.write_renewal(&path, &updated).unwrap();
    let backups: Vec<_> = fs::read_dir(&sample.0)
        .unwrap()
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|v| v == "bak"))
        .collect();
    assert_eq!(backups.len(), 1);
    assert_eq!(fs::read(&backups[0]).unwrap(), bytes);
    fast(&HostRecipe::load(&path).unwrap());
    assert!(legacy.write_renewal(&path, &updated).is_err());
    old["exe_digest"]["unknown"] = true.into();
    assert!(serde_json::from_value::<HostRecipe>(old).is_err());
}
