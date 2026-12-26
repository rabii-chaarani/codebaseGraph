mod comparison;
mod objects;
mod paths;
mod records;
use super::MetadataDecision;
pub(super) use records::parse_raw_diff;
use std::path::Path;

const FAILED: &str = "git-acquisition-failed";

pub(super) fn acquire_and_classify(
    repo: &Path,
    base_sha: &str,
    head_sha: &str,
) -> MetadataDecision {
    classify(repo, base_sha, head_sha)
        .unwrap_or_else(|reason_code| MetadataDecision::Full { reason_code })
}

fn classify(repo: &Path, base_sha: &str, head_sha: &str) -> Result<MetadataDecision, &'static str> {
    if !repo.is_dir() {
        return Err(FAILED);
    }
    objects::verify_commit(repo, base_sha).map_err(|_| FAILED)?;
    objects::verify_commit(repo, head_sha).map_err(|_| FAILED)?;
    comparison::verify_ancestor(repo, base_sha, head_sha)?;
    let raw = comparison::read(repo, base_sha, head_sha)?;
    let entries = parse_raw_diff(&raw)?;
    paths::validate(&entries)?;
    paths::classify(repo, base_sha, head_sha)
}
