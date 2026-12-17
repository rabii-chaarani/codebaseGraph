mod build;
mod legacy;
use super::parse_version;

pub(in crate::macos) fn parse_macos_minimum(text: &str) -> Result<(u32, u32, u32), String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut versions = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let command = lines[index].trim();
        if command == "cmd LC_VERSION_MIN_MACOSX" {
            index += 1;
            if let Some(value) = legacy::read(&lines, &mut index) {
                versions.push(parse_version(value)?);
            }
        } else if command == "cmd LC_BUILD_VERSION" {
            index += 1;
            if let Some(minimum) = build::read(&lines, &mut index)? {
                versions.push(parse_version(minimum)?);
            }
            continue;
        }
        index += 1;
    }
    if versions.len() != 1 {
        return Err(format!(
            "expected one macOS minimum-version load command, found {versions:?}"
        ));
    }
    Ok(versions[0])
}
