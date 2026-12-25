use std::{path::Path, process::Command};

pub(crate) fn parse_otool_output(text: &str) -> Vec<String> {
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }
            Some(
                trimmed
                    .split(" (")
                    .next()
                    .unwrap_or(trimmed)
                    .trim()
                    .to_owned(),
            )
        })
        .collect()
}

pub(crate) fn inspect_linked_libraries(executable: &Path) -> Vec<String> {
    let Ok(output) = Command::new("/usr/bin/otool")
        .arg("-L")
        .arg(executable)
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    parse_otool_output(&String::from_utf8_lossy(&output.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_otool_linked_libraries() {
        let sample = "/Applications/Demo.app/Contents/MacOS/Demo:\n\t@rpath/Electron Framework.framework/Electron Framework (compatibility version 0.0.0)\n\t/System/Library/Frameworks/WebKit.framework/Versions/A/WebKit (compatibility version 1.0.0)\n";
        let libs = parse_otool_output(sample);
        assert_eq!(
            libs,
            vec![
                "@rpath/Electron Framework.framework/Electron Framework",
                "/System/Library/Frameworks/WebKit.framework/Versions/A/WebKit",
            ]
        );
    }
}
