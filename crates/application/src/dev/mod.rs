//! Minimal page-increment preparation. No editable workspace or concrete backend.
use injectra_core::{Error, ErrorKind, Result, TargetRef};
use injectra_web::{Bundle, WebBackend};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;

pub struct Revision {
    pub bundle_id: String,
    pub hash: String,
    pub files: Value,
    pub program: String,
    pub js_start_line: usize,
    pub js_lines: usize,
}
fn content(bundle: &Bundle) -> Value {
    json!([
        bundle.id,
        bundle.js,
        bundle.css,
        bundle.html,
        bundle.html_mode,
        bundle.css_mode,
        bundle.mount_mode
    ])
}
impl Revision {
    /// Locate a user-script frame in an execution error using a caller-supplied
    /// transport frame matcher (e.g. bootstrap's `is_request_frame_for_revision`).
    pub fn source_location_with(
        &self,
        error: &str,
        mut match_frame: impl FnMut(&str, &str) -> bool,
    ) -> Option<Value> {
        for frame in error.lines().filter(|l| match_frame(l, &self.hash)) {
            let mut parts = frame.trim_end_matches(')').rsplitn(3, ':');
            let column = parts.next()?.parse::<usize>().ok()?;
            let line = parts.next()?.parse::<usize>().ok()?;
            if line >= self.js_start_line && line < self.js_start_line + self.js_lines {
                return Some(
                    json!({"file":self.files["js"],"line":line-self.js_start_line+1,"column":column}),
                );
            }
        }
        None
    }

    /// Locate a user-script frame referencing this revision's `injectra://increment/` URL.
    pub fn source_location(&self, error: &str) -> Option<Value> {
        let needle = format!("injectra://increment/{}/", self.hash);
        self.source_location_with(error, |frame, _| frame.contains(&needle))
    }

    /// Double capture refuses edits observed during reading; callers debounce saves.
    pub fn load(manifest: &Path) -> Result<Self> {
        let (bundle, assets) = Bundle::load_with_assets(manifest)?;
        let (again, again_assets) = Bundle::load_with_assets(manifest)?;
        if assets != again_assets || content(&bundle) != content(&again) {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "Increment changed during capture",
            ));
        }
        let digest = Sha256::digest(
            serde_json::to_vec(&json!([
                assets.js,
                assets.css,
                assets.html,
                content(&bundle)
            ]))
            .unwrap(),
        );
        let hash: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        let files = json!({
            "manifest": manifest,
            "js": assets.js,
            "css": assets.css,
            "html": assets.html,
        });
        let compiled = injectra_web::compile_apply(&bundle)?;
        let line = compiled.user_js_start_line;
        let mut program = compiled.source;
        program.push_str(&format!(
            "\n//# sourceURL=injectra://increment/{hash}/page.js?user_start={line}\n"
        ));
        Ok(Self {
            bundle_id: bundle.id,
            hash,
            files,
            program,
            js_start_line: line,
            js_lines: bundle.js.lines().count(),
        })
    }
}

/// Tracks attempts, not merely successful saves. Execution is always explicitly dispatched.
#[derive(Default)]
pub struct Updates {
    last_attempt: Option<String>,
}
impl Updates {
    pub fn changed(&self, revision: &Revision) -> bool {
        self.last_attempt.as_ref() != Some(&revision.hash)
    }
    pub fn apply(
        &mut self,
        backend: &dyn WebBackend,
        target: &TargetRef,
        revision: &Revision,
    ) -> Result<Value> {
        self.last_attempt = Some(revision.hash.clone());
        crate::execute(backend, target, &revision.program)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn loads_dev_revision_with_utf8_bom_manifest() {
        let dir = std::env::temp_dir().join(format!(
            "injectra-dev-bom-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let manifest = dir.join("manifest.json");
        fs::write(
            &manifest,
            "\u{feff}{\"version\":1,\"id\":\"dev.bom\",\"js\":\"page.js\"}",
        )
        .unwrap();
        fs::write(
            dir.join("page.js"),
            "console.log('bom');\nthrow new Error('boom');",
        )
        .unwrap();
        let rev = Revision::load(&manifest).unwrap();
        assert_eq!(rev.bundle_id, "dev.bom");
        assert_eq!(rev.files["js"], "page.js");
        let stack = format!(
            "Error: boom\n    at injectra://increment/{}/page.js:{}:7",
            rev.hash,
            rev.js_start_line + 1
        );
        assert_eq!(
            rev.source_location(&stack),
            Some(json!({"file": "page.js", "line": 2, "column": 7}))
        );
        let custom_stack = format!(
            "Error: boom\n    at custom://req?rev={}:{}:3",
            rev.hash, rev.js_start_line
        );
        assert_eq!(
            rev.source_location_with(&custom_stack, |f, h| f.contains(&format!("rev={h}"))),
            Some(json!({"file": "page.js", "line": 1, "column": 3}))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn revision_hash_changes_on_css_mode_and_mount_mode() {
        let dir = std::env::temp_dir().join(format!(
            "injectra-dev-modes-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let manifest = dir.join("manifest.json");
        fs::write(dir.join("page.js"), "console.log('modes');").unwrap();
        fs::write(dir.join("page.css"), ".x { color: red; }").unwrap();

        fs::write(
            &manifest,
            r#"{"version":1,"id":"dev.modes","js":"page.js","css":"page.css"}"#,
        )
        .unwrap();
        let base = Revision::load(&manifest).unwrap();

        fs::write(
            &manifest,
            r#"{"version":1,"id":"dev.modes","js":"page.js","css":"page.css","css_mode":"adopted-stylesheet"}"#,
        )
        .unwrap();
        let adopted = Revision::load(&manifest).unwrap();
        assert_ne!(base.hash, adopted.hash);

        fs::write(
            &manifest,
            r#"{"version":1,"id":"dev.modes","js":"page.js","css":"page.css","css_mode":"adopted-stylesheet","mount_mode":"shadow"}"#,
        )
        .unwrap();
        let shadow = Revision::load(&manifest).unwrap();
        assert_ne!(adopted.hash, shadow.hash);
        assert_ne!(base.hash, shadow.hash);

        let _ = fs::remove_dir_all(&dir);
    }
}
