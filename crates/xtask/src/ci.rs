mod flagged;
mod index;
mod worktree;
use flagged::verify_flagged_tracked_file;
use index::verify_index_entry;
use worktree::verify_worktree_blob;
mod generated;
mod lock;
use lock::{recognize_candidate_lock, recognize_lock};
mod toml;
use toml::{recognize_toml, TomlTarget};
mod manifest;
mod transition;
use manifest::recognize_manifest;
use transition::classify_metadata_diff;
mod diff;
use diff::acquire_and_classify;
mod git;
mod mode;
use git::git;
pub(crate) use mode::run_ci_mode;
mod candidate;
pub(crate) use candidate::{validate_release_candidate, validate_release_tag};
mod changelog;
mod version;
pub(crate) use changelog::release_notes;
use version::parse_version;

use std::collections::BTreeMap;
use std::path::Path;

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

pub(super) fn verify_checkout(root: &Path, expected_sha: &str) -> Result<(), String> {
    if !is_full_sha(expected_sha) {
        return Err("source SHA must be a full 40-character hexadecimal commit".to_string());
    }
    let root = std::fs::canonicalize(root)
        .map_err(|_| "could not resolve source checkout root".to_string())?;
    if !root.is_dir() {
        return Err("source checkout root is not a directory".to_string());
    }
    let head = git(
        &root,
        ["rev-parse", "--verify", "--end-of-options", "HEAD^{commit}"],
        256,
    )
    .map_err(|_| "could not read source checkout HEAD".to_string())?;
    if !head.status.success() {
        return Err("could not read source checkout HEAD".to_string());
    }
    let actual_sha = String::from_utf8(head.stdout)
        .map_err(|_| "source checkout HEAD is not valid UTF-8".to_string())?;
    if !actual_sha.trim().eq_ignore_ascii_case(expected_sha) {
        return Err("source checkout HEAD does not match --source-sha".to_string());
    }

    let staged = git(
        &root,
        ["diff", "--cached", "--quiet", expected_sha, "--"],
        0,
    )
    .map_err(|_| "could not verify source checkout index state".to_string())?;
    match staged.status.code() {
        Some(0) => {}
        Some(1) => {
            return Err(
                "source checkout has staged tracked changes relative to --source-sha".to_string(),
            )
        }
        _ => return Err("could not verify source checkout index state".to_string()),
    }

    let tree = git(
        &root,
        ["ls-tree", "-r", "-z", "--full-tree", expected_sha, "--"],
        MAX_DIFF_OUTPUT,
    )
    .map_err(|_| "could not inspect tracked source tree".to_string())?;
    if !tree.status.success() {
        return Err("could not inspect tracked source tree".to_string());
    }
    let mut tracked = BTreeMap::new();
    for record in tree
        .stdout
        .split(|byte| *byte == 0)
        .filter(|row| !row.is_empty())
    {
        let record = std::str::from_utf8(record)
            .map_err(|_| "tracked source tree listing is invalid".to_string())?;
        let (entry, path) = record
            .split_once('\t')
            .ok_or_else(|| "tracked source tree listing is invalid".to_string())?;
        let fields: Vec<&str> = entry.split_ascii_whitespace().collect();
        if fields.len() != 3
            || !is_full_sha(fields[2])
            || !matches!(fields[0], "100644" | "100755" | "120000" | "160000")
            || tracked
                .insert(
                    path.to_string(),
                    (fields[0].to_string(), fields[2].to_string()),
                )
                .is_some()
        {
            return Err(format!("tracked source tree entry is malformed: {path}"));
        }
    }
    for relative in METADATA_PATHS {
        if !tracked.contains_key(relative) {
            return Err(format!(
                "required release metadata is not tracked: {relative}"
            ));
        }
    }

    let flagged_paths = git(&root, ["ls-files", "-v", "-z"], MAX_DIFF_OUTPUT)
        .map_err(|_| "could not inspect source checkout index flags".to_string())?;
    if !flagged_paths.status.success() {
        return Err("could not inspect source checkout index flags".to_string());
    }
    for entry in flagged_paths
        .stdout
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
    {
        let Some((&tag, rest)) = entry.split_first() else {
            return Err("source checkout index listing is invalid".to_string());
        };
        let Some(path_bytes) = rest.strip_prefix(b" ") else {
            return Err("source checkout index listing is invalid".to_string());
        };
        if tag == b'S' || tag.is_ascii_lowercase() {
            let relative = std::str::from_utf8(path_bytes)
                .map_err(|_| "flagged tracked path is not valid UTF-8".to_string())?;
            let Some((mode, blob)) = tracked.get(relative) else {
                return Err(format!(
                    "flagged tracked path is absent from expected source tree: {relative}"
                ));
            };
            verify_index_entry(&root, expected_sha, relative, mode, blob)?;
            verify_flagged_tracked_file(&root, relative, mode, blob)?;
        }
    }
    for relative in METADATA_PATHS {
        let Some((mode, _blob)) = tracked.get(relative) else {
            return Err(format!(
                "required release metadata is not tracked: {relative}"
            ));
        };
        if !matches!(mode.as_str(), "100644" | "100755") {
            return Err(format!(
                "required release metadata is not a regular tracked file: {relative}"
            ));
        }
        let blob = &tracked[relative].1;
        verify_index_entry(&root, expected_sha, relative, mode, blob)?;
        verify_worktree_blob(&root, relative, mode, blob)?;
        let mut path = root.clone();
        let components: Vec<_> = Path::new(relative).components().collect();
        for (index, component) in components.iter().enumerate() {
            path.push(component.as_os_str());
            let metadata = std::fs::symlink_metadata(&path)
                .map_err(|_| format!("required release metadata is unavailable: {relative}"))?;
            let leaf = index + 1 == components.len();
            if metadata.file_type().is_symlink()
                || if leaf {
                    !metadata.is_file()
                } else {
                    !metadata.is_dir()
                }
            {
                return Err(format!(
                    "required release metadata is not a regular tracked file: {relative}"
                ));
            }
            let canonical = std::fs::canonicalize(&path)
                .map_err(|_| format!("required release metadata is unavailable: {relative}"))?;
            if !canonical.starts_with(&root) {
                return Err(format!(
                    "required release metadata escapes the source checkout: {relative}"
                ));
            }
        }
    }

    let worktree = git(
        &root,
        [
            "-c",
            "diff.autoRefreshIndex=false",
            "diff",
            "--quiet",
            expected_sha,
            "--",
        ],
        0,
    )
    .map_err(|_| "could not verify source checkout tracked state".to_string())?;
    match worktree.status.code() {
        Some(0) => {}
        Some(1) => {
            return Err("source checkout has tracked changes relative to --source-sha".to_string())
        }
        _ => return Err("could not verify source checkout tracked state".to_string()),
    }
    Ok(())
}

#[cfg(test)]
mod tests;
