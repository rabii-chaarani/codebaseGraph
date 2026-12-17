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

fn verify_index_entry(
    root: &Path,
    expected_sha: &str,
    relative: &str,
    expected_mode: &str,
    expected_blob: &str,
) -> Result<(), String> {
    let index_pathspec = format!(":(literal){relative}");
    let index = git(
        root,
        ["ls-files", "--stage", "-z", "--", &index_pathspec],
        512,
    )
    .map_err(|_| format!("could not inspect required release metadata index: {relative}"))?;
    if !index.status.success() {
        return Err(format!(
            "could not inspect required release metadata index: {relative}"
        ));
    }
    let records: Vec<&[u8]> = index
        .stdout
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
        .collect();
    if records.len() != 1 {
        return Err(format!(
            "required release metadata index entry is missing or ambiguous: {relative}"
        ));
    }
    let record = std::str::from_utf8(records[0])
        .map_err(|_| format!("required release metadata index entry is invalid: {relative}"))?;
    let (metadata, path) = record
        .split_once('\t')
        .ok_or_else(|| format!("required release metadata index entry is invalid: {relative}"))?;
    let fields: Vec<&str> = metadata.split_ascii_whitespace().collect();
    if path != relative
        || fields.len() != 3
        || fields[0] != expected_mode
        || fields[1] != expected_blob
        || fields[2] != "0"
    {
        return Err(format!(
            "source checkout index differs from --source-sha: {relative}"
        ));
    }
    let tree_pathspec = format!(":(literal){relative}");
    let tree = git(
        root,
        ["ls-tree", "-z", expected_sha, "--", &tree_pathspec],
        512,
    )
    .map_err(|_| format!("could not verify committed metadata entry: {relative}"))?;
    if !tree.status.success() {
        return Err(format!(
            "could not verify committed metadata entry: {relative}"
        ));
    }
    let entries: Vec<&[u8]> = tree
        .stdout
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
        .collect();
    if entries.len() != 1 {
        return Err(format!(
            "committed metadata entry is missing or ambiguous: {relative}"
        ));
    }
    let tree = std::str::from_utf8(entries[0])
        .map_err(|_| format!("committed metadata entry is invalid: {relative}"))?;
    let (metadata, path) = tree
        .split_once('\t')
        .ok_or_else(|| format!("committed metadata entry is invalid: {relative}"))?;
    let fields: Vec<&str> = metadata.split_ascii_whitespace().collect();
    if path != relative
        || fields.len() != 3
        || fields[0] != expected_mode
        || fields[1] != "blob"
        || fields[2] != expected_blob
    {
        return Err(format!(
            "committed metadata entry differs from source identity: {relative}"
        ));
    }
    Ok(())
}

fn verify_worktree_blob(
    root: &Path,
    relative: &str,
    expected_mode: &str,
    expected_blob: &str,
) -> Result<(), String> {
    let path_option = format!("--path={relative}");
    let actual = git(root, ["hash-object", &path_option, "--", relative], 256)
        .map_err(|_| format!("could not hash tracked worktree file: {relative}"))?;
    if !actual.status.success() || String::from_utf8_lossy(&actual.stdout).trim() != expected_blob {
        return Err(format!(
            "source checkout has tracked changes in worktree: {relative}"
        ));
    }
    if let Some(actual_executable) = worktree_executable(root, relative)? {
        if expected_mode == "100755" && !actual_executable
            || expected_mode == "100644" && actual_executable
        {
            return Err(format!(
                "source checkout has tracked mode changes in worktree: {relative}"
            ));
        }
    }
    Ok(())
}

fn worktree_executable(root: &Path, relative: &str) -> Result<Option<bool>, String> {
    let configured = git(root, ["config", "--bool", "--get", "core.filemode"], 32)
        .map_err(|_| format!("could not read Git filemode setting: {relative}"))?;
    match configured.status.code() {
        Some(1) => {}
        Some(0) if String::from_utf8_lossy(&configured.stdout).trim() == "false" => {
            return Ok(None)
        }
        Some(0) if String::from_utf8_lossy(&configured.stdout).trim() == "true" => {}
        _ => return Err(format!("Git filemode setting is invalid: {relative}")),
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let metadata = std::fs::symlink_metadata(root.join(relative))
            .map_err(|_| format!("could not inspect tracked mode: {relative}"))?;
        Ok(Some(metadata.mode() & 0o111 != 0))
    }
    #[cfg(not(unix))]
    {
        let _ = (root, relative);
        Ok(None)
    }
}

fn verify_flagged_tracked_file(
    root: &Path,
    relative: &str,
    mode: &str,
    blob: &str,
) -> Result<(), String> {
    let path = Path::new(relative);
    if path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        return Err("flagged tracked path is invalid".to_string());
    }
    let mut current = root.to_path_buf();
    let components: Vec<_> = path.components().collect();
    for (index, component) in components.iter().enumerate() {
        current.push(component.as_os_str());
        let metadata = std::fs::symlink_metadata(&current)
            .map_err(|_| format!("flagged tracked worktree path is unavailable: {relative}"))?;
        let leaf = index + 1 == components.len();
        if metadata.file_type().is_symlink() {
            if !leaf || mode != "120000" {
                return Err(format!(
                    "flagged tracked path type differs from source mode: {relative}"
                ));
            }
            let target = std::fs::read_link(&current)
                .map_err(|_| format!("could not read flagged symlink target: {relative}"))?;
            let target_bytes = symlink_target_bytes(&target)
                .map_err(|_| format!("flagged symlink target is not representable: {relative}"))?;
            let expected = git(root, ["cat-file", "blob", blob], MAX_BLOB_SIZE as usize)
                .map_err(|_| format!("could not read expected symlink blob: {relative}"))?;
            if !expected.status.success() || expected.stdout != target_bytes {
                return Err(format!(
                    "source checkout has tracked symlink changes: {relative}"
                ));
            }
            return Ok(());
        }
        if if leaf {
            !metadata.is_file()
        } else {
            !metadata.is_dir()
        } {
            return Err(format!(
                "flagged tracked path is not a regular worktree file: {relative}"
            ));
        }
        let canonical = std::fs::canonicalize(&current)
            .map_err(|_| format!("flagged tracked worktree path is unavailable: {relative}"))?;
        if !canonical.starts_with(root) {
            return Err(format!(
                "flagged tracked path escapes source checkout: {relative}"
            ));
        }
    }
    if mode == "120000" {
        return Err(format!(
            "flagged tracked symlink is not a symlink: {relative}"
        ));
    }
    verify_worktree_blob(root, relative, mode, blob)
}

fn symlink_target_bytes(path: &Path) -> Result<Vec<u8>, ()> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Ok(path.as_os_str().as_bytes().to_vec())
    }
    #[cfg(windows)]
    {
        path.to_str()
            .map(|value| value.as_bytes().to_vec())
            .ok_or(())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(())
    }
}

#[cfg(test)]
mod tests;
