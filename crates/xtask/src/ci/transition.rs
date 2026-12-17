mod changes;
mod mask;
mod versions;

use super::{changelog::changelog_transition, MetadataDecision, METADATA_PATHS};
pub(super) use mask::masked_equal;
use std::collections::BTreeMap;

type Files = BTreeMap<String, Vec<u8>>;
type Change = (String, String);
const INELIGIBLE: &str = "metadata-not-eligible";

pub(super) fn classify_metadata_diff(base: &Files, head: &Files) -> MetadataDecision {
    classify(base, head).unwrap_or_else(|reason_code| MetadataDecision::Full { reason_code })
}

fn classify(base: &Files, head: &Files) -> Result<MetadataDecision, &'static str> {
    if !complete(base) || !complete(head) {
        return Err("changed-path-set");
    }
    let versions = changes::collect(base, head).map_err(|_| INELIGIBLE)?;
    let (old_version, new_version) = versions::verify(&versions)?;
    changelog_transition(
        &base["CHANGELOG.md"],
        &head["CHANGELOG.md"],
        old_version,
        new_version,
    )
    .map_err(|_| INELIGIBLE)?;
    Ok(MetadataDecision::Eligible {
        old_version: old_version.to_owned(),
        new_version: new_version.to_owned(),
    })
}

fn complete(files: &Files) -> bool {
    files.len() == METADATA_PATHS.len()
        && METADATA_PATHS.iter().all(|path| files.contains_key(*path))
}
