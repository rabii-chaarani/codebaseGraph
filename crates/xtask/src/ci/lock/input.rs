use super::{
    super::toml::{assignment, parse_table},
    package, LockPackage,
};

pub(in crate::ci) fn parse_lock_packages(bytes: &[u8]) -> Result<Vec<LockPackage>, ()> {
    let text = crate::ci::generated::checked_text(bytes)?;
    let mut packages = Vec::new();
    let mut current = None;
    let mut offset = 0;
    for raw in text.split_inclusive('\n') {
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if let Some(previous) = current.take() {
                packages.push(previous);
            }
            current = section(trimmed)?;
        } else if let (Some(package), Some((key, value, start))) =
            (current.as_mut(), assignment(line, offset))
        {
            package::record(package, key, value, start)?;
        }
        offset += raw.len();
    }
    packages.extend(current);
    Ok(packages)
}

fn section(line: &str) -> Result<Option<LockPackage>, ()> {
    parse_table(line).ok_or(())?;
    Ok((line == "[[package]]").then(LockPackage::default))
}
