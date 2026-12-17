use super::{parse_version, release_notes, ReleaseCandidate};
use std::{collections::BTreeMap, path::Path};
mod identities;
mod input;
mod validation;
#[cfg(test)]
pub(super) use input::normalize_crlf_pairs;

type Blobs = BTreeMap<&'static str, Vec<u8>>;

fn candidate_version(value: &str) -> Result<(String, (u64, u64, u64)), String> {
    let parsed = parse_version(value).ok_or_else(|| {
        format!("release version must be strict X.Y.Z without leading zeroes: {value:?}")
    })?;
    Ok((value.to_string(), parsed))
}

pub(crate) fn validate_release_tag(tag: &str) -> Result<String, String> {
    let version = tag
        .strip_prefix('v')
        .ok_or_else(|| format!("release tag must match vX.Y.Z, got {tag:?}"))?;
    candidate_version(version).map(|(value, _)| value)
}

pub(crate) fn validate_release_candidate(
    root: &Path,
    expected_version: Option<&str>,
) -> Result<ReleaseCandidate, String> {
    let blobs = input::load(root)?;
    let versions = identities::collect(&blobs)?;
    let version = validation::validate(&versions, expected_version)?;
    let changelog = std::str::from_utf8(&blobs["CHANGELOG.md"])
        .map_err(|_| "CHANGELOG.md is not valid UTF-8".to_string())?;
    let notes = release_notes(changelog, &version)?;
    Ok(ReleaseCandidate { version, notes })
}
