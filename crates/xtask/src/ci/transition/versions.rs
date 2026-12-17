use super::{super::parse_version, Change, INELIGIBLE};

pub(super) fn verify(versions: &[Change]) -> Result<(&str, &str), &'static str> {
    let first = versions.first().ok_or(INELIGIBLE)?;
    if versions.iter().any(|change| change != first) {
        return Err("version-mismatch");
    }
    let (old, new) = first;
    let invalid = "version-transition-invalid";
    if parse_version(new).ok_or(invalid)? <= parse_version(old).ok_or(invalid)? {
        return Err(invalid);
    }
    Ok((old, new))
}
