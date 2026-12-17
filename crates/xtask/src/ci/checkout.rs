mod changes;
mod flags;
mod identity;
mod listing;
mod location;
mod metadata;
mod tree;

#[cfg(test)]
pub(super) use listing::parse_tree;
use std::collections::BTreeMap;
use std::path::Path;
type Tracked = BTreeMap<String, (String, String)>;

pub(crate) fn verify_checkout(root: &Path, expected_sha: &str) -> Result<(), String> {
    let root = identity::resolve(root, expected_sha)?;
    changes::staged(&root, expected_sha)?;
    let tracked = tree::load(&root, expected_sha)?;
    flags::verify(&root, expected_sha, &tracked)?;
    metadata::verify(&root, expected_sha, &tracked)?;
    changes::worktree(&root, expected_sha)
}
