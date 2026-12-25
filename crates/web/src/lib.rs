//! Bundle loading and compilation share one browser runtime across all engines.
mod bundle;
mod contracts;
pub mod dom;
pub mod rpc;
pub mod selector;
pub use bundle::{Bundle, BundleAssets, CssMode, HtmlMode, MountMode, validate_id};
pub use contracts::{
    LifecycleEvent, PAGE_EVALUATE, PAGE_PRELOAD, PageContext, PreloadRegistration, PreloadSession,
    WEB_TARGETS_FRAMES, WEB_TARGETS_GUEST_VIEW, WebBackend, WebSession, WebTarget,
};
pub use rpc::{PageRpc, RpcWebBackend, decode_targets};
pub use selector::{ContextFilter, MatchCardinality, TargetSelector, glob_match};

use injectra_core::Result;
use serde_json::{Value, json};

const RUNTIME: &str = include_str!("../../../web/runtime.js");
const PRELOAD_WAIT_MS: u64 = 10_000;
pub const POLICY_ERROR_PREFIX: &str = "[injectra:policy:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledProgram {
    pub source: String,
    pub user_js_start_line: usize,
}

fn build_apply_request(bundle: &Bundle, wait_ms: Option<u64>) -> Result<Value> {
    let mut request = match bundle.html_mode {
        HtmlMode::InnerHtml => json!({
            "operation": "apply",
            "id": bundle.id,
            "css": bundle.css,
            "html": bundle.html,
        }),
        HtmlMode::Dom => {
            let dom_nodes = if bundle.html.is_empty() {
                Vec::new()
            } else {
                dom::compile_html_to_dom(&bundle.html)?
            };
            json!({
                "operation": "apply",
                "id": bundle.id,
                "css": bundle.css,
                "html": "",
                "dom": dom_nodes,
            })
        }
    };
    if bundle.css_mode == CssMode::AdoptedStylesheet {
        request["cssMode"] = json!("adopted-stylesheet");
    }
    if bundle.mount_mode == MountMode::Shadow {
        request["mountMode"] = json!("shadow");
    }
    if let Some(ms) = wait_ms {
        request["waitMs"] = json!(ms);
    }
    Ok(request)
}

fn compile_apply_program(bundle: &Bundle, wait_ms: Option<u64>) -> Result<CompiledProgram> {
    let request = build_apply_request(bundle, wait_ms)?;
    // The script is deliberately executable source, whereas CSS/HTML/DOM/id are JSON data.
    // Never interpolate those data fields into executable JavaScript literals.
    let prefix = format!(
        "({RUNTIME})({}, async (context) => {{\n",
        serde_json::to_string(&request).expect("request serializes")
    );
    let user_js_start_line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
    let source = format!("{prefix}{}\n}})", bundle.js);
    Ok(CompiledProgram {
        source,
        user_js_start_line,
    })
}

pub fn compile_apply(bundle: &Bundle) -> Result<CompiledProgram> {
    compile_apply_program(bundle, None)
}

pub fn apply(bundle: &Bundle) -> Result<String> {
    Ok(compile_apply(bundle)?.source)
}

/// Compile a bundle program configured with a longer DOM readiness window for DocumentStart preload.
pub fn preload_apply(bundle: &Bundle) -> Result<String> {
    Ok(compile_apply_program(bundle, Some(PRELOAD_WAIT_MS))?.source)
}

pub fn remove(id: &str) -> Result<String> {
    bundle::validate_id(id)?;
    Ok(format!(
        "({RUNTIME})({}, null)",
        json!({"operation":"remove", "id":id})
    ))
}

pub fn list() -> String {
    format!("({RUNTIME})({}, null)", json!({"operation": "list"}))
}

pub fn page_state() -> String {
    "(() => ({ readyState: typeof document !== 'undefined' ? document.readyState : null, visibilityState: typeof document !== 'undefined' ? document.visibilityState : null, hasFocus: typeof document !== 'undefined' && typeof document.hasFocus === 'function' ? Boolean(document.hasFocus()) : false, href: typeof location !== 'undefined' ? String(location.href || '') : '', title: typeof document !== 'undefined' ? String(document.title || '') : '' }))()".to_owned()
}

pub fn evaluate_expression(expression: &str) -> Result<String> {
    if expression.trim().is_empty() {
        return Err("evaluation expression must not be empty".into());
    }
    Ok(format!(
        "(async () => {{\n  const __injectraValue = await (\n{expression}\n  );\n  return __injectraValue === undefined ? null : __injectraValue;\n}})()"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_program_targets_shared_runtime_list_operation() {
        let program = list();
        assert!(program.contains("injectraRuntime"));
        assert!(program.contains(r#""operation":"list""#));
    }

    #[test]
    fn page_state_program_reads_standard_document_and_location_fields() {
        let program = page_state();
        for field in ["readyState", "visibilityState", "hasFocus", "href", "title"] {
            assert!(program.contains(field), "missing {field} in {program}");
        }
    }

    #[test]
    fn evaluate_expression_rejects_blank_and_normalizes_undefined() {
        assert!(evaluate_expression("   \n\t ").is_err());
        let program = evaluate_expression("({ ok: true }) // trailing comment").unwrap();
        assert!(program.contains("await (\n({ ok: true }) // trailing comment\n  );"));
        assert!(program.contains("__injectraValue === undefined ? null : __injectraValue"));
    }

    #[test]
    fn dom_html_mode_compiles_safe_tree_and_rejects_script_before_execution() {
        let ok_bundle = Bundle {
            id: "tt.bundle".into(),
            css: "button{}".into(),
            html: r#"<button data-k="1">Ok</button><svg><circle r="2"/></svg>"#.into(),
            js: String::new(),
            html_mode: HtmlMode::Dom,
            css_mode: CssMode::Style,
            mount_mode: MountMode::Light,
        };
        let program = apply(&ok_bundle).unwrap();
        assert!(program.contains(r#""html":"""#));
        assert!(program.contains(r#""dom":[{"a":[["data-k","1"]],"c":["Ok"],"t":"button"}"#));
        assert!(program.contains(r#""ns":"svg""#));
        assert!(!program.contains(r#""cssMode":"#));
        assert!(!program.contains(r#""mountMode":"#));

        let opt_in = Bundle {
            id: "optin.bundle".into(),
            css: "button{}".into(),
            html: "<button>Hi</button>".into(),
            js: String::new(),
            html_mode: HtmlMode::Dom,
            css_mode: CssMode::AdoptedStylesheet,
            mount_mode: MountMode::Shadow,
        };
        let opt_prog = apply(&opt_in).unwrap();
        assert!(opt_prog.contains(r#""cssMode":"adopted-stylesheet""#));
        assert!(opt_prog.contains(r#""mountMode":"shadow""#));

        let bad_bundle = Bundle {
            id: "tt.bad".into(),
            css: String::new(),
            html: "<script>alert(1)</script>".into(),
            js: String::new(),
            html_mode: HtmlMode::Dom,
            css_mode: CssMode::Style,
            mount_mode: MountMode::Light,
        };
        let err = apply(&bad_bundle).unwrap_err();
        assert_eq!(err.kind, injectra_core::ErrorKind::InvalidInput);
        assert_eq!(err.certainty, injectra_core::Certainty::NotExecuted);

        let srcdoc_bundle = Bundle {
            id: "tt.srcdoc".into(),
            css: String::new(),
            html: r#"<iframe srcdoc="<p>bad</p>"></iframe>"#.into(),
            js: String::new(),
            html_mode: HtmlMode::Dom,
            css_mode: CssMode::Style,
            mount_mode: MountMode::Light,
        };
        let srcdoc_err = apply(&srcdoc_bundle).unwrap_err();
        assert_eq!(srcdoc_err.kind, injectra_core::ErrorKind::InvalidInput);
        assert_eq!(srcdoc_err.certainty, injectra_core::Certainty::NotExecuted);

        let preload_program = preload_apply(&ok_bundle).unwrap();
        assert!(preload_program.contains(r#""waitMs":10000"#));
        assert!(preload_program.contains(r#""dom":[{"a":[["data-k","1"]]"#));
    }

    #[test]
    fn compile_apply_reports_exact_user_js_start_line() {
        let bundle = Bundle {
            id: "line.check".into(),
            css: String::new(),
            html: String::new(),
            js: "const marker = 42;\nreturn marker;".into(),
            html_mode: HtmlMode::InnerHtml,
            css_mode: CssMode::Style,
            mount_mode: MountMode::Light,
        };
        let compiled = compile_apply(&bundle).unwrap();
        let line = compiled
            .source
            .lines()
            .nth(compiled.user_js_start_line - 1)
            .unwrap();
        assert_eq!(line, "const marker = 42;");
    }
}
