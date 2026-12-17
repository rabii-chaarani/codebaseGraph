use super::{
    super::{classify_metadata_diff, MetadataDecision, METADATA_PATHS},
    objects::read_blob,
    records::RawDiffEntry,
    FAILED,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(super) fn validate(entries: &[RawDiffEntry]) -> Result<(), &'static str> {
    if entries
        .iter()
        .any(|entry| entry.old_mode != "100644" || entry.new_mode != "100644")
    {
        return Err("unsafe-file-mode");
    }
    let expected: BTreeSet<&str> = METADATA_PATHS.into_iter().collect();
    let actual: BTreeSet<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
    if actual != expected || entries.len() != METADATA_PATHS.len() {
        return Err("changed-path-set");
    }
    Ok(())
}

pub(super) fn classify(
    repo: &Path,
    base_sha: &str,
    head_sha: &str,
) -> Result<MetadataDecision, &'static str> {
    let mut base = BTreeMap::new();
    let mut head = BTreeMap::new();
    for path in METADATA_PATHS {
        base.insert(
            path.to_string(),
            read_blob(repo, base_sha, path).map_err(|_| FAILED)?,
        );
        head.insert(
            path.to_string(),
            read_blob(repo, head_sha, path).map_err(|_| FAILED)?,
        );
    }
    Ok(classify_metadata_diff(&base, &head))
}
