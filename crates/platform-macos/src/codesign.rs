use std::{path::Path, process::Command};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodeSignSummary {
    pub signed: bool,
    pub adhoc: bool,
    pub hardened_runtime: bool,
    pub sandboxed: bool,
    pub allow_dyld_env: bool,
    pub disable_library_validation: bool,
    pub get_task_allow: bool,
}

/// Parse an XML plist entitlement payload in-process without spawning `plutil` per key.
fn xml_entitlement_true(xml: &str, key: &str) -> bool {
    let needle = format!("<key>{key}</key>");
    let mut cursor = 0;
    while let Some(offset) = xml[cursor..].find(&needle) {
        let after = cursor + offset + needle.len();
        let rest = xml[after..].trim_start();
        if rest.starts_with("<true/>") || rest.starts_with("<true />") {
            return true;
        }
        cursor = after;
    }
    false
}

pub(crate) fn parse_entitlements_xml(xml: &str, summary: &mut CodeSignSummary) {
    summary.sandboxed = xml_entitlement_true(xml, "com.apple.security.app-sandbox");
    summary.allow_dyld_env = xml_entitlement_true(
        xml,
        "com.apple.security.cs.allow-dyld-environment-variables",
    );
    summary.disable_library_validation =
        xml_entitlement_true(xml, "com.apple.security.cs.disable-library-validation");
    summary.get_task_allow = xml_entitlement_true(xml, "com.apple.security.get-task-allow")
        || xml_entitlement_true(xml, "get-task-allow");
}

pub(crate) fn inspect_codesign(app: &Path) -> CodeSignSummary {
    let mut summary = CodeSignSummary::default();
    if let Ok(output) = Command::new("/usr/bin/codesign")
        .args(["-dv"])
        .arg(app)
        .output()
    {
        summary.signed = output.status.success();
        let stderr = String::from_utf8_lossy(&output.stderr);
        for line in stderr.lines() {
            let trimmed = line.trim();
            if trimmed == "Signature=adhoc" {
                summary.adhoc = true;
            }
            if (trimmed.starts_with("CodeDirectory") || trimmed.contains("flags="))
                && trimmed.contains("(runtime)")
            {
                summary.hardened_runtime = true;
            }
        }
    }
    if let Ok(output) = Command::new("/usr/bin/codesign")
        .args(["-d", "--entitlements", "-", "--xml"])
        .arg(app)
        .output()
        && output.status.success()
        && !output.stdout.is_empty()
    {
        parse_entitlements_xml(&String::from_utf8_lossy(&output.stdout), &mut summary);
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_entitlement_flags_in_process_without_plutil() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>com.apple.security.app-sandbox</key>
  <false/>
  <key>com.apple.security.cs.allow-dyld-environment-variables</key>
  <true/>
  <key>com.apple.security.cs.disable-library-validation</key>
  <true />
  <key>get-task-allow</key>
  <true/>
</dict></plist>"#;
        let mut summary = CodeSignSummary::default();
        parse_entitlements_xml(xml, &mut summary);
        assert!(!summary.sandboxed);
        assert!(summary.allow_dyld_env);
        assert!(summary.disable_library_validation);
        assert!(summary.get_task_allow);
    }
}
