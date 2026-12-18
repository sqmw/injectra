//! Declarative, transient-free target selection over Web targets and frame contexts.
use crate::contracts::{PageContext, WebTarget};
use injectra_core::{Certainty, Error, ErrorKind, Phase, Result};
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetSelector {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_exact: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_glob: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_exact: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_contains: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_glob: Option<String>,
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

impl TargetSelector {
    pub fn requires_frames(&self) -> bool {
        matches!(
            self.context,
            ContextFilter::SubFrame | ContextFilter::GuestView | ContextFilter::Any
        )
    }

    pub fn validate(&self) -> Result<()> {
        check_non_empty("url_exact", self.url_exact.as_deref())?;
        check_non_empty("url_prefix", self.url_prefix.as_deref())?;
        check_non_empty("url_glob", self.url_glob.as_deref())?;
        check_non_empty("title_exact", self.title_exact.as_deref())?;
        check_non_empty("title_contains", self.title_contains.as_deref())?;
        check_non_empty("title_glob", self.title_glob.as_deref())?;
        Ok(())
    }

    pub fn matches(&self, target: &WebTarget) -> bool {
        let context_ok = matches!(
            (self.context, &target.context),
            (ContextFilter::MainFrame, PageContext::MainFrame)
                | (ContextFilter::SubFrame, PageContext::SubFrame { .. })
                | (ContextFilter::GuestView, PageContext::GuestView { .. })
                | (ContextFilter::Any, _)
        );
        if !context_ok {
            return false;
        }
        if let Some(ref exact) = self.url_exact
            && target.url != *exact
        {
            return false;
        }
        if let Some(ref prefix) = self.url_prefix
            && !target.url.starts_with(prefix.as_str())
        {
            return false;
        }
        if let Some(ref glob) = self.url_glob
            && !glob_match(glob, &target.url)
        {
            return false;
        }
        if let Some(ref exact) = self.title_exact
            && target.title != *exact
        {
            return false;
        }
        if let Some(ref sub) = self.title_contains
            && !target.title.contains(sub.as_str())
        {
            return false;
        }
        if let Some(ref glob) = self.title_glob
            && !glob_match(glob, &target.title)
        {
            return false;
        }
        true
    }

    pub fn select<'a>(&self, targets: &'a [WebTarget]) -> Result<Vec<&'a WebTarget>> {
        self.validate()?;
        let matched: Vec<&'a WebTarget> = targets.iter().filter(|t| self.matches(t)).collect();
        if matched.is_empty() {
            return Err(Error::new(
                ErrorKind::TargetNotFound,
                Phase::Discover,
                Certainty::NotExecuted,
                format!("No Web target matched selector ({:?})", self.context),
            ));
        }
        if self.cardinality == MatchCardinality::ExactOne && matched.len() > 1 {
            let summaries: Vec<String> = matched
                .iter()
                .map(|t| {
                    format!(
                        "{} (title={:?}, url={:?})",
                        t.reference.key(),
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
                    name: None,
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

        // Zero match -> TargetNotFound (NotExecuted)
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

        // Multiple hits with ExactOne -> AmbiguousTarget (NotExecuted)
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
}
