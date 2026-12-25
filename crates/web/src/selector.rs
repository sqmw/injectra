//! Declarative, transient-free target selection over Web targets and frame contexts.
use crate::contracts::{PageContext, WebTarget};
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ContextFilter {
    #[default]
    MainFrame,
    SubFrame,
    GuestView,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatchCardinality {
    #[default]
    ExactOne,
    AllMatching,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetSelector {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_exact: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_glob: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub url_exclude_globs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_exact: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_contains: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_glob: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_url_glob: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_type: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub ignore_case: bool,
    #[serde(default)]
    pub context: ContextFilter,
    #[serde(default)]
    pub cardinality: MatchCardinality,
}

/// Iterative linear-time glob matching (`*` matches 0+ chars, `?` matches 1 char) without recursion.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_pi, mut star_ti) = (None, 0usize);

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_pi = Some(pi);
            star_ti = ti;
            pi += 1;
        } else if let Some(sp) = star_pi {
            star_ti += 1;
            ti = star_ti;
            pi = sp + 1;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

fn eq_text(text: &str, expected: &str, ignore_case: bool) -> bool {
    if ignore_case {
        text.to_lowercase() == expected.to_lowercase()
    } else {
        text == expected
    }
}

fn starts_with_text(text: &str, prefix: &str, ignore_case: bool) -> bool {
    if ignore_case {
        text.to_lowercase().starts_with(&prefix.to_lowercase())
    } else {
        text.starts_with(prefix)
    }
}

fn contains_text(text: &str, needle: &str, ignore_case: bool) -> bool {
    if ignore_case {
        text.to_lowercase().contains(&needle.to_lowercase())
    } else {
        text.contains(needle)
    }
}

fn glob_match_cased(pattern: &str, text: &str, ignore_case: bool) -> bool {
    if ignore_case {
        glob_match(&pattern.to_lowercase(), &text.to_lowercase())
    } else {
        glob_match(pattern, text)
    }
}

fn check_non_empty(name: &str, value: Option<&str>) -> Result<()> {
    if let Some(raw) = value
        && raw.is_empty()
    {
        return Err(Error::prepare(
            ErrorKind::InvalidInput,
            format!("TargetSelector.{name} must not be empty when specified"),
        ));
    }
    Ok(())
}

fn context_label(ctx: &PageContext) -> String {
    match ctx {
        PageContext::MainFrame => "main-frame".into(),
        PageContext::SubFrame { name, depth, .. } => match name {
            Some(frame_name) if !frame_name.is_empty() => {
                format!("sub-frame(depth={depth},name={frame_name})")
            }
            _ => format!("sub-frame(depth={depth})"),
        },
        PageContext::GuestView { guest_type, .. } => format!("guest-view({guest_type})"),
    }
}

fn truncate_display(value: &str, max_chars: usize) -> String {
    let mut chars = value.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}...")
    } else {
        head
    }
}

impl TargetSelector {
    pub fn requires_frames(&self) -> bool {
        matches!(
            self.context,
            ContextFilter::SubFrame | ContextFilter::GuestView | ContextFilter::Any
        ) || self.frame_name.is_some()
            || self.parent_url_glob.is_some()
            || self.guest_type.is_some()
    }

    pub fn requires_title(&self) -> bool {
        self.title_exact.is_some() || self.title_contains.is_some() || self.title_glob.is_some()
    }

    pub fn validate(&self) -> Result<()> {
        check_non_empty("url_exact", self.url_exact.as_deref())?;
        check_non_empty("url_prefix", self.url_prefix.as_deref())?;
        check_non_empty("url_glob", self.url_glob.as_deref())?;
        for pattern in &self.url_exclude_globs {
            if pattern.is_empty() {
                return Err(Error::prepare(
                    ErrorKind::InvalidInput,
                    "TargetSelector.url_exclude_globs entries must not be empty",
                ));
            }
        }
        check_non_empty("title_exact", self.title_exact.as_deref())?;
        check_non_empty("title_contains", self.title_contains.as_deref())?;
        check_non_empty("title_glob", self.title_glob.as_deref())?;
        check_non_empty("frame_name", self.frame_name.as_deref())?;
        check_non_empty("parent_url_glob", self.parent_url_glob.as_deref())?;
        check_non_empty("guest_type", self.guest_type.as_deref())?;

        if self.context == ContextFilter::MainFrame
            && (self.frame_name.is_some()
                || self.parent_url_glob.is_some()
                || self.guest_type.is_some())
        {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "TargetSelector frame_name, parent_url_glob, and guest_type require context sub-frame, guest-view, or any",
            ));
        }
        if self.context == ContextFilter::SubFrame && self.guest_type.is_some() {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "TargetSelector.guest_type cannot be combined with context=sub-frame",
            ));
        }
        if self.context == ContextFilter::GuestView && self.frame_name.is_some() {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "TargetSelector.frame_name cannot be combined with context=guest-view",
            ));
        }
        Ok(())
    }

    fn first_non_title_rejection(
        &self,
        target: &WebTarget,
        all_targets: &[WebTarget],
    ) -> Option<&'static str> {
        let context_ok = matches!(
            (self.context, &target.context),
            (ContextFilter::MainFrame, PageContext::MainFrame)
                | (ContextFilter::SubFrame, PageContext::SubFrame { .. })
                | (ContextFilter::GuestView, PageContext::GuestView { .. })
                | (ContextFilter::Any, _)
        );
        if !context_ok {
            return Some("context");
        }
        if let Some(ref exact) = self.url_exact
            && !eq_text(&target.url, exact, self.ignore_case)
        {
            return Some("url_exact");
        }
        if let Some(ref prefix) = self.url_prefix
            && !starts_with_text(&target.url, prefix, self.ignore_case)
        {
            return Some("url_prefix");
        }
        if let Some(ref glob) = self.url_glob
            && !glob_match_cased(glob, &target.url, self.ignore_case)
        {
            return Some("url_glob");
        }
        if self
            .url_exclude_globs
            .iter()
            .any(|pattern| glob_match_cased(pattern, &target.url, self.ignore_case))
        {
            return Some("url_exclude_globs");
        }
        if let Some(ref expected_name) = self.frame_name {
            match &target.context {
                PageContext::SubFrame {
                    name: Some(actual), ..
                } if eq_text(actual, expected_name, self.ignore_case) => {}
                _ => return Some("frame_name"),
            }
        }
        if let Some(ref expected_guest) = self.guest_type {
            match &target.context {
                PageContext::GuestView { guest_type, .. }
                    if eq_text(guest_type, expected_guest, self.ignore_case) => {}
                _ => return Some("guest_type"),
            }
        }
        if let Some(ref parent_glob) = self.parent_url_glob {
            let parent_id = match &target.context {
                PageContext::SubFrame { parent_id, .. } => Some(parent_id.as_str()),
                PageContext::GuestView { parent_id, .. } => parent_id.as_deref(),
                PageContext::MainFrame => None,
            };
            let parent = parent_id.and_then(|pid| {
                all_targets
                    .iter()
                    .find(|candidate| candidate.reference.key() == pid)
            });
            match parent {
                Some(parent_target)
                    if glob_match_cased(parent_glob, &parent_target.url, self.ignore_case) => {}
                _ => return Some("parent_url_glob"),
            }
        }
        None
    }

    fn first_rejection(
        &self,
        target: &WebTarget,
        all_targets: &[WebTarget],
    ) -> Option<&'static str> {
        if let Some(reason) = self.first_non_title_rejection(target, all_targets) {
            return Some(reason);
        }
        if let Some(ref exact) = self.title_exact
            && !eq_text(&target.title, exact, self.ignore_case)
        {
            return Some("title_exact");
        }
        if let Some(ref sub) = self.title_contains
            && !contains_text(&target.title, sub, self.ignore_case)
        {
            return Some("title_contains");
        }
        if let Some(ref glob) = self.title_glob
            && !glob_match_cased(glob, &target.title, self.ignore_case)
        {
            return Some("title_glob");
        }
        None
    }

    /// Returns true if all non-title predicates match (used to pre-filter candidates before lazy title probing).
    pub fn matches_non_title_in(&self, target: &WebTarget, all_targets: &[WebTarget]) -> bool {
        self.first_non_title_rejection(target, all_targets)
            .is_none()
    }

    pub fn matches_in(&self, target: &WebTarget, all_targets: &[WebTarget]) -> bool {
        self.first_rejection(target, all_targets).is_none()
    }

    pub fn matches(&self, target: &WebTarget) -> bool {
        self.matches_in(target, &[])
    }

    pub fn select<'a>(&self, targets: &'a [WebTarget]) -> Result<Vec<&'a WebTarget>> {
        self.validate()?;
        let mut matched = Vec::new();
        let mut rejections: BTreeMap<&'static str, usize> = BTreeMap::new();
        for target in targets {
            match self.first_rejection(target, targets) {
                None => matched.push(target),
                Some(reason) => *rejections.entry(reason).or_insert(0) += 1,
            }
        }
        if matched.is_empty() {
            let reason_summary = if rejections.is_empty() {
                "none".to_owned()
            } else {
                rejections
                    .iter()
                    .map(|(k, v)| format!("{k}={v}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let samples: Vec<String> = targets
                .iter()
                .take(6)
                .map(|t| {
                    format!(
                        "[{}] {} | title={:?} | url={:?}",
                        context_label(&t.context),
                        t.reference.key(),
                        truncate_display(&t.title, 80),
                        truncate_display(&t.url, 160),
                    )
                })
                .collect();
            return Err(Error::new(
                ErrorKind::TargetNotFound,
                Phase::Discover,
                Certainty::NotExecuted,
                format!(
                    "No Web target matched selector ({:?}): observed={}, rejected_by={{{reason_summary}}}, samples=[{}]",
                    self.context,
                    targets.len(),
                    samples.join("; ")
                ),
            ));
        }
        if self.cardinality == MatchCardinality::ExactOne && matched.len() > 1 {
            let summaries: Vec<String> = matched
                .iter()
                .map(|t| {
                    format!(
                        "{} (context={}, title={:?}, url={:?})",
                        t.reference.key(),
                        context_label(&t.context),
                        t.title,
                        t.url
                    )
                })
                .collect();
            return Err(Error::new(
                ErrorKind::AmbiguousTarget,
                Phase::Discover,
                Certainty::NotExecuted,
                format!(
                    "Expected ExactOne Web target but {} matched: [{}]",
                    matched.len(),
                    summaries.join("; ")
                ),
            ));
        }
        Ok(matched)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use injectra_core::{BackendId, TargetRef};

    fn make_target(
        id: &BackendId,
        key: &str,
        title: &str,
        url: &str,
        ctx: PageContext,
    ) -> WebTarget {
        WebTarget {
            reference: TargetRef::new(id, key),
            title: title.into(),
            url: url.into(),
            context: ctx,
        }
    }

    #[test]
    fn glob_match_handles_wildcards_utf8_and_backtracking() {
        assert!(glob_match("*", ""));
        assert!(glob_match(
            "https://*/app/*",
            "https://example.com/app/home"
        ));
        assert!(!glob_match(
            "https://*/app/*",
            "http://example.com/app/home"
        ));
        assert!(glob_match("标题?测试*", "标题1测试页"));
        assert!(!glob_match("标题?测试", "标题12测试"));
        assert!(glob_match("***a*b***c", "xxxa_b_c"));
    }

    #[test]
    fn selector_enforces_contexts_cardinality_empty_fields_and_no_transient_ids() {
        let id = BackendId::fresh();
        let targets = vec![
            make_target(
                &id,
                "main-1",
                "Injectra Main",
                "file:///app/index.html",
                PageContext::MainFrame,
            ),
            make_target(
                &id,
                "main-2",
                "Injectra Settings",
                "file:///app/settings.html",
                PageContext::MainFrame,
            ),
            make_target(
                &id,
                "sub-1",
                "Child Frame",
                "file:///app/sub.html",
                PageContext::SubFrame {
                    parent_id: "main-1".into(),
                    frame_id: "f1".into(),
                    depth: 1,
                    name: Some("editor-pane".into()),
                },
            ),
            make_target(
                &id,
                "gv-1",
                "Guest",
                "https://guest.local/view",
                PageContext::GuestView {
                    parent_id: Some("main-1".into()),
                    guest_type: "webview".into(),
                },
            ),
        ];

        // Exact single MainFrame match
        let single = TargetSelector {
            url_glob: Some("*index.html".into()),
            ..Default::default()
        };
        assert!(!single.requires_frames());
        let hit = single.select(&targets).unwrap();
        assert_eq!(hit.len(), 1);
        assert_eq!(hit[0].reference.key(), "main-1");

        // SubFrame context selection
        let sub = TargetSelector {
            url_glob: Some("*sub.html".into()),
            context: ContextFilter::SubFrame,
            ..Default::default()
        };
        assert!(sub.requires_frames());
        assert_eq!(sub.select(&targets).unwrap()[0].reference.key(), "sub-1");

        // GuestView context selection
        let guest = TargetSelector {
            context: ContextFilter::GuestView,
            ..Default::default()
        };
        assert!(guest.requires_frames());
        assert_eq!(guest.select(&targets).unwrap()[0].reference.key(), "gv-1");

        // Zero match -> TargetNotFound (NotExecuted) with diagnostics
        let miss = TargetSelector {
            title_exact: Some("Missing".into()),
            ..Default::default()
        }
        .select(&targets)
        .unwrap_err();
        assert_eq!(
            (miss.kind, miss.certainty),
            (ErrorKind::TargetNotFound, Certainty::NotExecuted)
        );
        let msg = miss.to_string();
        assert!(msg.contains("observed=4"), "{msg}");
        assert!(msg.contains("title_exact=2"), "{msg}");
        assert!(msg.contains("context=2"), "{msg}");
        assert!(msg.contains("main-1"), "{msg}");

        // Multiple hits with ExactOne -> AmbiguousTarget (NotExecuted) with context
        let ambiguous = TargetSelector {
            title_contains: Some("Injectra".into()),
            context: ContextFilter::MainFrame,
            cardinality: MatchCardinality::ExactOne,
            ..Default::default()
        }
        .select(&targets)
        .unwrap_err();
        assert_eq!(
            (ambiguous.kind, ambiguous.certainty),
            (ErrorKind::AmbiguousTarget, Certainty::NotExecuted)
        );
        assert!(ambiguous.to_string().contains("context=main-frame"));

        // Multiple hits with AllMatching -> Ok(2)
        let multi = TargetSelector {
            title_contains: Some("Injectra".into()),
            context: ContextFilter::MainFrame,
            cardinality: MatchCardinality::AllMatching,
            ..Default::default()
        }
        .select(&targets)
        .unwrap();
        assert_eq!(multi.len(), 2);

        // Empty filter strings rejected
        let empty_err = TargetSelector {
            url_glob: Some(String::new()),
            ..Default::default()
        }
        .validate()
        .unwrap_err();
        assert_eq!(empty_err.kind, ErrorKind::InvalidInput);

        // Transient target_id denied at serde boundary
        let json_with_tid = r#"{"url_glob":"*","target_id":"abc"}"#;
        assert!(serde_json::from_str::<TargetSelector>(json_with_tid).is_err());
    }

    #[test]
    fn supports_url_excludes_frame_predicates_parent_url_and_case_insensitivity() {
        let id = BackendId::fresh();
        let targets = vec![
            make_target(
                &id,
                "main-1",
                "Workspace · Editor",
                "https://app.local/workspace/1",
                PageContext::MainFrame,
            ),
            make_target(
                &id,
                "main-devtools",
                "DevTools",
                "devtools://devtools/bundled/inspector.html",
                PageContext::MainFrame,
            ),
            make_target(
                &id,
                "sub-editor",
                "Document",
                "https://cdn.local/editor.html",
                PageContext::SubFrame {
                    parent_id: "main-1".into(),
                    frame_id: "f1".into(),
                    depth: 1,
                    name: Some("EditorFrame".into()),
                },
            ),
            make_target(
                &id,
                "sub-ad",
                "Other",
                "https://cdn.local/editor.html",
                PageContext::SubFrame {
                    parent_id: "main-devtools".into(),
                    frame_id: "f2".into(),
                    depth: 1,
                    name: Some("OtherFrame".into()),
                },
            ),
            make_target(
                &id,
                "gv-1",
                "Embedded",
                "https://embed.local/view",
                PageContext::GuestView {
                    parent_id: Some("main-1".into()),
                    guest_type: "WebView".into(),
                },
            ),
        ];

        // url_exclude_globs filters out devtools:// while matching workspace
        let excluded = TargetSelector {
            url_exclude_globs: vec!["devtools://*".into()],
            context: ContextFilter::MainFrame,
            ..Default::default()
        };
        let hit = excluded.select(&targets).unwrap();
        assert_eq!(hit.len(), 1);
        assert_eq!(hit[0].reference.key(), "main-1");

        // frame_name + parent_url_glob + ignore_case
        let frame = TargetSelector {
            context: ContextFilter::SubFrame,
            frame_name: Some("editorframe".into()),
            parent_url_glob: Some("https://APP.LOCAL/workspace/*".into()),
            ignore_case: true,
            ..Default::default()
        };
        assert!(frame.requires_frames());
        let hit = frame.select(&targets).unwrap();
        assert_eq!(hit.len(), 1);
        assert_eq!(hit[0].reference.key(), "sub-editor");

        // guest_type + parent_url_glob + ignore_case
        let guest = TargetSelector {
            context: ContextFilter::GuestView,
            guest_type: Some("webview".into()),
            parent_url_glob: Some("https://app.local/*".into()),
            ignore_case: true,
            ..Default::default()
        };
        let hit = guest.select(&targets).unwrap();
        assert_eq!(hit.len(), 1);
        assert_eq!(hit[0].reference.key(), "gv-1");

        // Invalid combinations rejected at validate()
        assert_eq!(
            TargetSelector {
                context: ContextFilter::MainFrame,
                frame_name: Some("f".into()),
                ..Default::default()
            }
            .validate()
            .unwrap_err()
            .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            TargetSelector {
                context: ContextFilter::SubFrame,
                guest_type: Some("webview".into()),
                ..Default::default()
            }
            .validate()
            .unwrap_err()
            .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            TargetSelector {
                context: ContextFilter::GuestView,
                frame_name: Some("f".into()),
                ..Default::default()
            }
            .validate()
            .unwrap_err()
            .kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            TargetSelector {
                url_exclude_globs: vec![String::new()],
                ..Default::default()
            }
            .validate()
            .unwrap_err()
            .kind,
            ErrorKind::InvalidInput
        );

        // Old v1 JSON without new fields still deserializes cleanly
        let legacy: TargetSelector =
            serde_json::from_str(r#"{"url_glob":"*index.html","context":"main-frame"}"#).unwrap();
        assert!(legacy.url_exclude_globs.is_empty());
        assert!(!legacy.ignore_case);
    }
}
