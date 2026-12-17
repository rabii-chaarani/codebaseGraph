mod candidate;
mod changelog;
mod checkout;
mod diff;
mod flagged;
mod generated;
mod git;
mod index;
mod lock;
mod manifest;
mod mode;
mod toml;
mod transition;
mod version;
mod worktree;

pub(crate) use candidate::{validate_release_candidate, validate_release_tag};
pub(crate) use changelog::release_notes;
pub(crate) use checkout::verify_checkout;
use diff::acquire_and_classify;
use flagged::verify_flagged_tracked_file;
use git::git;
use index::verify_index_entry;
use lock::{recognize_candidate_lock, recognize_lock};
use manifest::recognize_manifest;
pub(crate) use mode::run_ci_mode;
use toml::{recognize_toml, TomlTarget};
use transition::classify_metadata_diff;
use version::parse_version;
use worktree::verify_worktree_blob;

const METADATA_PATHS: [&str; 6] = [
    ".release-please-manifest.json",
    "Cargo.toml",
    "Cargo.lock",
    "CHANGELOG.md",
    "crates/k-wiki/Cargo.toml",
    "crates/xtask/Cargo.toml",
];
const MAX_DIFF_OUTPUT: usize = 2 * 1024 * 1024;
const MAX_BLOB_SIZE: u64 = 2 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
enum MetadataDecision {
    Eligible {
        old_version: String,
        new_version: String,
    },
    Full {
        reason_code: &'static str,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ReleaseCandidate {
    pub(super) version: String,
    pub(super) notes: String,
}

#[derive(Debug, Clone, Copy)]
struct Span {
    start: usize,
    end: usize,
}

fn is_full_sha(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests;
