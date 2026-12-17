use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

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

#[derive(Debug, Serialize)]
struct CiModeOutput<'a> {
    schema_version: u32,
    mode: &'static str,
    reason_code: &'static str,
    base_sha: &'a str,
    head_sha: &'a str,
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

#[derive(Default)]
struct LockPackage {
    name: Option<String>,
    version: Option<(String, Span)>,
    source_seen: bool,
    checksum_seen: bool,
    duplicate_key: bool,
    keys_seen: BTreeSet<String>,
}

fn candidate_version(value: &str) -> Result<(String, (u64, u64, u64)), String> {
    let parsed = parse_version(value).ok_or_else(|| {
        format!("release version must be strict X.Y.Z without leading zeroes: {value:?}")
    })?;
    Ok((value.to_string(), parsed))
}

pub(super) fn validate_release_tag(tag: &str) -> Result<String, String> {
    let version = tag
        .strip_prefix('v')
        .ok_or_else(|| format!("release tag must match vX.Y.Z, got {tag:?}"))?;
    candidate_version(version).map(|(value, _)| value)
}

pub(super) fn validate_release_candidate(
    root: &Path,
    expected_version: Option<&str>,
) -> Result<ReleaseCandidate, String> {
    let paths = [
        ".release-please-manifest.json",
        "Cargo.toml",
        "Cargo.lock",
        "CHANGELOG.md",
        "crates/k-wiki/Cargo.toml",
        "crates/xtask/Cargo.toml",
    ];
    let mut blobs = BTreeMap::new();
    for path in paths {
        let bytes = std::fs::read(root.join(path))
            .map_err(|error| format!("could not read release metadata {path}: {error}"))?;
        if bytes.len() as u64 > MAX_BLOB_SIZE {
            return Err(format!(
                "release metadata {path} exceeds the supported size"
            ));
        }
        blobs.insert(path, normalize_crlf_pairs(&bytes));
    }

    let root_versions = recognize_toml(&blobs["Cargo.toml"], TomlTarget::Package, "codebase-graph")
        .map_err(|_| {
            "root Cargo.toml has unsupported or ambiguous generated metadata".to_string()
        })?;
    let wiki_versions = recognize_toml(
        &blobs["crates/k-wiki/Cargo.toml"],
        TomlTarget::Wiki,
        "k-wiki",
    )
    .map_err(|_| "k-wiki Cargo.toml has unsupported or ambiguous generated metadata".to_string())?;
    let xtask_versions = recognize_toml(
        &blobs["crates/xtask/Cargo.toml"],
        TomlTarget::Package,
        "xtask",
    )
    .map_err(|_| "xtask Cargo.toml has unsupported or ambiguous generated metadata".to_string())?;
    let manifest = recognize_manifest(&blobs[".release-please-manifest.json"]).map_err(|_| {
        "release manifest has unsupported or ambiguous generated metadata".to_string()
    })?;
    let lock = recognize_candidate_lock(&blobs["Cargo.lock"])
        .map_err(|_| "Cargo.lock has unsupported or ambiguous workspace metadata".to_string())?;

    let mut versions = vec![
        ("root package", root_versions[0].0.as_str()),
        ("k-wiki package", wiki_versions[0].0.as_str()),
        (
            "k-wiki local codebase-graph dependency",
            wiki_versions[1].0.as_str(),
        ),
        ("xtask package", xtask_versions[0].0.as_str()),
        ("release manifest", manifest.0.as_str()),
        ("workspace codebase-graph lock identity", lock[0].as_str()),
        ("workspace k-wiki lock identity", lock[1].as_str()),
        ("workspace xtask lock identity", lock[2].as_str()),
    ];
    let version = versions[0].1.to_string();
    let (_, version_parts) = candidate_version(&version)?;
    for (identity, value) in versions.drain(..) {
        if value != version {
            return Err(format!(
                "{identity} version {value:?} does not match {version:?}"
            ));
        }
        candidate_version(value)?;
    }
    if let Some(expected) = expected_version {
        let (_, expected_parts) = candidate_version(expected)?;
        if expected_parts != version_parts {
            return Err(format!(
                "selected release version {expected:?} does not match source {version:?}"
            ));
        }
    }

    let changelog = std::str::from_utf8(&blobs["CHANGELOG.md"])
        .map_err(|_| "CHANGELOG.md is not valid UTF-8".to_string())?;
    let notes = release_notes(changelog, &version)?;
    Ok(ReleaseCandidate { version, notes })
}

fn normalize_crlf_pairs(bytes: &[u8]) -> Vec<u8> {
    let mut normalized = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\r' && bytes.get(index + 1) == Some(&b'\n') {
            normalized.push(b'\n');
            index += 2;
        } else {
            normalized.push(bytes[index]);
            index += 1;
        }
    }
    normalized
}

pub(super) fn release_notes(changelog: &str, version: &str) -> Result<String, String> {
    let linked = format!("## [{version}](");
    let plain = format!("## {version}");
    let mut matches = 0;
    let mut collecting = false;
    let mut notes = Vec::new();
    for line in changelog.lines() {
        if line.starts_with("## ") {
            let selected = line.starts_with(&linked)
                || line == plain
                || line.starts_with(&format!("{plain} "));
            collecting = selected;
            matches += usize::from(selected);
        }
        if collecting {
            notes.push(line);
        }
    }
    if matches != 1 || notes.iter().skip(1).all(|line| line.trim().is_empty()) {
        return Err(format!(
            "expected one nonempty changelog section for {version}"
        ));
    }
    Ok(notes.join("\n").trim().to_string())
}

pub(super) fn run_ci_mode(args: Vec<String>) -> Result<(), String> {
    let mut repo = None;
    let mut base_sha = None;
    let mut head_sha = None;
    let mut args = args.into_iter();
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("ci-mode requires a value after {flag}"))?;
        let slot = match flag.as_str() {
            "--repo" => &mut repo,
            "--base-sha" => &mut base_sha,
            "--head-sha" => &mut head_sha,
            _ => return Err(format!("unknown ci-mode option: {flag}")),
        };
        if slot.replace(value).is_some() {
            return Err(format!("ci-mode option repeated: {flag}"));
        }
    }
    let repo = repo.ok_or_else(|| "ci-mode requires --repo <git-object-checkout>".to_string())?;
    let base_sha = base_sha.ok_or_else(|| "ci-mode requires --base-sha <full-sha>".to_string())?;
    let head_sha = head_sha.ok_or_else(|| "ci-mode requires --head-sha <full-sha>".to_string())?;
    if !is_full_sha(&base_sha) || !is_full_sha(&head_sha) {
        return Err("ci-mode requires full 40-character hexadecimal commit SHAs".to_string());
    }
    let decision = acquire_and_classify(Path::new(&repo), &base_sha, &head_sha);
    let (mode, reason_code) = match decision {
        MetadataDecision::Eligible { .. } => ("lightweight", "metadata-only-version-bump"),
        MetadataDecision::Full { reason_code } => ("full", reason_code),
    };
    let output = CiModeOutput {
        schema_version: 1,
        mode,
        reason_code,
        base_sha: &base_sha,
        head_sha: &head_sha,
    };
    let stdout = std::io::stdout();
    let mut stdout = stdout.lock();
    serde_json::to_writer(&mut stdout, &output)
        .map_err(|error| format!("write ci-mode JSON: {error}"))?;
    stdout
        .write_all(b"\n")
        .map_err(|error| format!("write ci-mode output: {error}"))
}

fn is_full_sha(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn acquire_and_classify(repo: &Path, base_sha: &str, head_sha: &str) -> MetadataDecision {
    if !repo.is_dir()
        || verify_commit(repo, base_sha).is_err()
        || verify_commit(repo, head_sha).is_err()
    {
        return MetadataDecision::Full {
            reason_code: "git-acquisition-failed",
        };
    }
    match git(
        repo,
        ["merge-base", "--is-ancestor", base_sha, head_sha],
        4096,
    ) {
        Ok(output) if output.status.success() => {}
        Ok(output) if output.status.code() == Some(1) => {
            return MetadataDecision::Full {
                reason_code: "base-not-ancestor",
            }
        }
        _ => {
            return MetadataDecision::Full {
                reason_code: "git-acquisition-failed",
            }
        }
    }
    let output = match git(
        repo,
        [
            "diff-tree",
            "--raw",
            "--no-abbrev",
            "-r",
            "-z",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            base_sha,
            head_sha,
            "--",
        ],
        MAX_DIFF_OUTPUT,
    ) {
        Ok(output) if output.status.success() && output.stdout.len() <= MAX_DIFF_OUTPUT => output,
        _ => {
            return MetadataDecision::Full {
                reason_code: "git-acquisition-failed",
            }
        }
    };
    let entries = match parse_raw_diff(&output.stdout) {
        Ok(entries) => entries,
        Err(reason_code) => return MetadataDecision::Full { reason_code },
    };
    if entries
        .iter()
        .any(|entry| entry.old_mode != "100644" || entry.new_mode != "100644")
    {
        return MetadataDecision::Full {
            reason_code: "unsafe-file-mode",
        };
    }
    let expected: BTreeSet<&str> = METADATA_PATHS.into_iter().collect();
    let actual: BTreeSet<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
    if actual != expected || entries.len() != METADATA_PATHS.len() {
        return MetadataDecision::Full {
            reason_code: "changed-path-set",
        };
    }
    let mut base = BTreeMap::new();
    let mut head = BTreeMap::new();
    for path in METADATA_PATHS {
        match (
            read_blob(repo, base_sha, path),
            read_blob(repo, head_sha, path),
        ) {
            (Ok(old), Ok(new)) => {
                base.insert(path.to_string(), old);
                head.insert(path.to_string(), new);
            }
            _ => {
                return MetadataDecision::Full {
                    reason_code: "git-acquisition-failed",
                }
            }
        }
    }
    classify_metadata_diff(&base, &head)
}

struct GitOutput {
    status: ExitStatus,
    stdout: Vec<u8>,
}

struct RawDiffEntry {
    old_mode: String,
    new_mode: String,
    status: String,
    path: String,
}

fn parse_raw_diff(bytes: &[u8]) -> Result<Vec<RawDiffEntry>, &'static str> {
    if bytes.len() > MAX_DIFF_OUTPUT {
        return Err("git-acquisition-failed");
    }
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    let mut fields = bytes.split(|byte| *byte == 0).peekable();
    let mut entries = Vec::new();
    while let Some(record) = fields.next() {
        if record.is_empty() {
            if fields.peek().is_none() {
                break;
            }
            return Err("git-acquisition-failed");
        }
        let record = std::str::from_utf8(record).map_err(|_| "git-acquisition-failed")?;
        let fields_in_record: Vec<&str> = record.split_ascii_whitespace().collect();
        if fields_in_record.len() != 5
            || fields_in_record[0].len() != 7
            || !fields_in_record[0].starts_with(':')
            || !fields_in_record[0][1..]
                .bytes()
                .all(|byte| (b'0'..=b'7').contains(&byte))
            || !is_full_sha(fields_in_record[2])
            || !is_full_sha(fields_in_record[3])
        {
            return Err("git-acquisition-failed");
        }
        let raw_path = fields.next().ok_or("git-acquisition-failed")?;
        if raw_path.is_empty() {
            return Err("git-acquisition-failed");
        }
        let path = std::str::from_utf8(raw_path)
            .map_err(|_| "changed-path-set")?
            .to_string();
        let status = fields_in_record[4];
        if status != "M" {
            return Err(
                if matches!(status, "A" | "D" | "R" | "C" | "T" | "U" | "X" | "B") {
                    "changed-path-set"
                } else {
                    "git-acquisition-failed"
                },
            );
        }
        entries.push(RawDiffEntry {
            old_mode: fields_in_record[0].trim_start_matches(':').to_string(),
            new_mode: fields_in_record[1].to_string(),
            status: status.to_string(),
            path,
        });
    }
    if entries.iter().any(|entry| entry.status != "M") {
        return Err("changed-path-set");
    }
    Ok(entries)
}

fn verify_commit(repo: &Path, sha: &str) -> Result<(), ()> {
    let revision = format!("{sha}^{{commit}}");
    let output = git(
        repo,
        ["rev-parse", "--verify", "--end-of-options", &revision],
        256,
    )
    .map_err(|_| ())?;
    if !output.status.success() {
        return Err(());
    }
    let resolved = String::from_utf8(output.stdout).map_err(|_| ())?;
    if resolved.trim().eq_ignore_ascii_case(sha) {
        Ok(())
    } else {
        Err(())
    }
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

fn read_blob(repo: &Path, commit: &str, path: &str) -> Result<Vec<u8>, ()> {
    let object = format!("{commit}:{path}");
    let output =
        git(repo, ["cat-file", "blob", &object], MAX_BLOB_SIZE as usize).map_err(|_| ())?;
    if !output.status.success() || output.stdout.len() as u64 > MAX_BLOB_SIZE {
        return Err(());
    }
    Ok(output.stdout)
}

fn git<const N: usize>(repo: &Path, args: [&str; N], max_stdout: usize) -> Result<GitOutput, ()> {
    let mut command = Command::new("git");
    command
        .arg("--no-replace-objects")
        .args(args)
        .current_dir(repo)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0");
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_INDEX_FILE",
        "GIT_PREFIX",
        "GIT_NAMESPACE",
        "GIT_CONFIG",
        "GIT_CONFIG_SYSTEM",
        "GIT_CONFIG_GLOBAL",
        "GIT_CONFIG_PARAMETERS",
        "GIT_CONFIG_COUNT",
    ] {
        command.env_remove(name);
    }
    let mut child = command.spawn().map_err(|_| ())?;
    let stdout = child.stdout.take().ok_or(())?;
    let mut bounded = stdout.take(max_stdout as u64 + 1);
    let mut bytes = Vec::new();
    bounded.read_to_end(&mut bytes).map_err(|_| ())?;
    if bytes.len() > max_stdout {
        let _ = child.kill();
        let _ = child.wait();
        return Err(());
    }
    let status = child.wait().map_err(|_| ())?;
    Ok(GitOutput {
        status,
        stdout: bytes,
    })
}

fn classify_metadata_diff(
    base: &BTreeMap<String, Vec<u8>>,
    head: &BTreeMap<String, Vec<u8>>,
) -> MetadataDecision {
    if base.len() != 6
        || head.len() != 6
        || METADATA_PATHS
            .iter()
            .any(|path| !base.contains_key(*path) || !head.contains_key(*path))
    {
        return MetadataDecision::Full {
            reason_code: "changed-path-set",
        };
    }
    let mut versions = Vec::new();
    for (path, target, expected_name) in [
        ("Cargo.toml", TomlTarget::Package, "codebase-graph"),
        ("crates/k-wiki/Cargo.toml", TomlTarget::Wiki, "k-wiki"),
        ("crates/xtask/Cargo.toml", TomlTarget::Package, "xtask"),
    ] {
        let old = recognize_toml(&base[path], target, expected_name);
        let new = recognize_toml(&head[path], target, expected_name);
        let (Ok(old), Ok(new)) = (old, new) else {
            return MetadataDecision::Full {
                reason_code: "metadata-not-eligible",
            };
        };
        let old_spans: Vec<Span> = old.iter().map(|item| item.1).collect();
        let new_spans: Vec<Span> = new.iter().map(|item| item.1).collect();
        let equal = masked_equal(&base[path], &old_spans, &head[path], &new_spans);
        if old.len() != new.len() || !equal {
            return MetadataDecision::Full {
                reason_code: "metadata-not-eligible",
            };
        }
        versions.extend(old.into_iter().zip(new).map(|(old, new)| (old.0, new.0)));
    }
    let old_manifest = recognize_manifest(&base[".release-please-manifest.json"]);
    let new_manifest = recognize_manifest(&head[".release-please-manifest.json"]);
    let (Ok(old_manifest), Ok(new_manifest)) = (old_manifest, new_manifest) else {
        return MetadataDecision::Full {
            reason_code: "metadata-not-eligible",
        };
    };
    if !masked_equal(
        &base[".release-please-manifest.json"],
        &[old_manifest.1],
        &head[".release-please-manifest.json"],
        &[new_manifest.1],
    ) {
        return MetadataDecision::Full {
            reason_code: "metadata-not-eligible",
        };
    }
    versions.push((old_manifest.0, new_manifest.0));
    let old_lock = recognize_lock(&base["Cargo.lock"]);
    let new_lock = recognize_lock(&head["Cargo.lock"]);
    let (Ok(old_lock), Ok(new_lock)) = (old_lock, new_lock) else {
        return MetadataDecision::Full {
            reason_code: "metadata-not-eligible",
        };
    };
    let old_spans: Vec<Span> = old_lock.iter().map(|item| item.1).collect();
    let new_spans: Vec<Span> = new_lock.iter().map(|item| item.1).collect();
    if !masked_equal(
        &base["Cargo.lock"],
        &old_spans,
        &head["Cargo.lock"],
        &new_spans,
    ) {
        return MetadataDecision::Full {
            reason_code: "metadata-not-eligible",
        };
    }
    versions.extend(
        old_lock
            .into_iter()
            .zip(new_lock)
            .map(|(old, new)| (old.0, new.0)),
    );
    let Some((old_version, new_version)) = versions.first() else {
        return MetadataDecision::Full {
            reason_code: "metadata-not-eligible",
        };
    };
    if versions
        .iter()
        .any(|(old, new)| old != old_version || new != new_version)
    {
        return MetadataDecision::Full {
            reason_code: "version-mismatch",
        };
    }
    let (Some(old_parts), Some(new_parts)) =
        (parse_version(old_version), parse_version(new_version))
    else {
        return MetadataDecision::Full {
            reason_code: "version-transition-invalid",
        };
    };
    if new_parts <= old_parts {
        return MetadataDecision::Full {
            reason_code: "version-transition-invalid",
        };
    }
    match changelog_transition(
        &base["CHANGELOG.md"],
        &head["CHANGELOG.md"],
        old_version,
        new_version,
    ) {
        Ok(()) => MetadataDecision::Eligible {
            old_version: old_version.clone(),
            new_version: new_version.clone(),
        },
        Err(()) => MetadataDecision::Full {
            reason_code: "metadata-not-eligible",
        },
    }
}

fn masked_equal(old: &[u8], old_spans: &[Span], new: &[u8], new_spans: &[Span]) -> bool {
    if old_spans.len() != new_spans.len() {
        return false;
    }
    fn masked(bytes: &[u8], spans: &[Span]) -> Option<Vec<u8>> {
        let mut spans = spans.to_vec();
        spans.sort_by_key(|span| span.start);
        let mut out = Vec::new();
        let mut cursor = 0;
        for span in spans {
            if span.start < cursor || span.end < span.start || span.end > bytes.len() {
                return None;
            }
            out.extend_from_slice(&bytes[cursor..span.start]);
            out.extend_from_slice(b"<VERSION>");
            cursor = span.end;
        }
        out.extend_from_slice(&bytes[cursor..]);
        Some(out)
    }
    masked(old, old_spans).is_some_and(|old| masked(new, new_spans).is_some_and(|new| old == new))
}

fn recognize_manifest(bytes: &[u8]) -> Result<(String, Span), ()> {
    let text = std::str::from_utf8(bytes).map_err(|_| ())?;
    let prefix = "{\n  \".\": \"";
    let suffix = "\"\n}\n";
    let value = text
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix(suffix))
        .ok_or(())?;
    if value.is_empty() || value.contains(['\\', '"']) {
        return Err(());
    }
    let parsed: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| ())?;
    let object = parsed.as_object().ok_or(())?;
    if object.len() != 1 || object.get(".").and_then(serde_json::Value::as_str) != Some(value) {
        return Err(());
    }
    Ok((
        value.to_string(),
        Span {
            start: prefix.len(),
            end: prefix.len() + value.len(),
        },
    ))
}

#[derive(Clone, Copy)]
enum TomlTarget {
    Package,
    Wiki,
}

fn recognize_toml(
    bytes: &[u8],
    target: TomlTarget,
    expected_package_name: &str,
) -> Result<Vec<(String, Span)>, ()> {
    let text = std::str::from_utf8(bytes).map_err(|_| ())?;
    if text
        .as_bytes()
        .windows(3)
        .any(|window| window == [39, 39, 39])
        || text.contains("\"\"\"")
        || text.contains('\r')
    {
        return Err(());
    }
    let mut table = String::new();
    let mut package_tables = 0;
    let mut dependency_tables = 0;
    let mut package_name = None;
    let mut package_name_count = 0;
    let mut package_version = None;
    let mut dependency_version = None;
    let mut version_count = 0;
    let mut dep_count = 0;
    let mut offset = 0;
    for raw_line in text.split_inclusive('\n') {
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            offset += raw_line.len();
            continue;
        }
        if trimmed.starts_with('[') {
            let parsed = parse_table(trimmed).ok_or(())?;
            if parsed == "package" {
                package_tables += 1;
            }
            if parsed == "dependencies" {
                dependency_tables += 1;
            }
            if parsed == "dependencies.codebase-graph" {
                return Err(());
            }
            table = parsed;
            offset += raw_line.len();
            continue;
        }
        let Some((key, raw_value, value_offset)) = assignment(line, offset) else {
            offset += raw_line.len();
            continue;
        };
        if key == "name" && table == "package" {
            package_name_count += 1;
            package_name = Some(parse_quoted(raw_value, value_offset)?.0);
        }
        if key == "version" && table == "package" {
            version_count += 1;
            package_version = Some(parse_quoted(raw_value, value_offset)?);
        }
        if key == "codebase-graph" {
            if !matches!(target, TomlTarget::Wiki) || table != "dependencies" {
                return Err(());
            }
            dep_count += 1;
            dependency_version = Some(parse_dependency(raw_value, value_offset)?);
        }
        offset += raw_line.len();
    }
    if package_tables != 1
        || package_name_count != 1
        || package_name.as_deref() != Some(expected_package_name)
        || version_count != 1
    {
        return Err(());
    }
    let package_version = package_version.ok_or(())?;
    match target {
        TomlTarget::Package => Ok(vec![package_version]),
        TomlTarget::Wiki if dependency_tables == 1 && dep_count == 1 => {
            Ok(vec![package_version, dependency_version.ok_or(())?])
        }
        TomlTarget::Wiki => Err(()),
    }
}

fn parse_table(value: &str) -> Option<String> {
    if let Some(name) = value
        .strip_prefix("[[")
        .and_then(|value| value.strip_suffix("]]"))
    {
        if name.is_empty() || !name.bytes().all(is_bare_key) {
            return None;
        }
        return Some(name.to_string());
    }
    let name = value.strip_prefix('[')?.strip_suffix(']')?;
    if name.is_empty()
        || !name.bytes().all(|byte| {
            is_bare_key(byte) || matches!(byte, b'.' | b'\'' | b'(' | b')' | b'=' | b'\"')
        })
    {
        return None;
    }
    Some(name.to_string())
}

fn is_bare_key(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')
}

fn assignment(line: &str, offset: usize) -> Option<(&str, &str, usize)> {
    let (key, _) = line.split_once('=')?;
    let key = key.trim();
    if key.is_empty() || key.starts_with('#') {
        return None;
    }
    let equals = line.find('=')?;
    let value_leading = line[equals + 1..].len() - line[equals + 1..].trim_start().len();
    Some((
        key,
        line[equals + 1..].trim(),
        offset + equals + 1 + value_leading,
    ))
}

fn parse_quoted(value: &str, offset: usize) -> Result<(String, Span), ()> {
    if value.contains('#') {
        return Err(());
    }
    let inner = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .ok_or(())?;
    if inner.is_empty() || inner.contains(['\\', '"']) {
        return Err(());
    }
    Ok((
        inner.to_string(),
        Span {
            start: offset + 1,
            end: offset + 1 + inner.len(),
        },
    ))
}

fn parse_dependency(value: &str, offset: usize) -> Result<(String, Span), ()> {
    let prefix = "{ version = \"";
    let suffix = "\", path = \"../..\" }";
    let version = value
        .strip_prefix(prefix)
        .and_then(|value| value.strip_suffix(suffix))
        .ok_or(())?;
    if version.is_empty() {
        return Err(());
    }
    Ok((
        version.to_string(),
        Span {
            start: offset + prefix.len(),
            end: offset + prefix.len() + version.len(),
        },
    ))
}

fn recognize_lock(bytes: &[u8]) -> Result<Vec<(String, Span)>, ()> {
    let packages = parse_lock_packages(bytes)?;
    let mut spans = Vec::new();
    for name in ["codebase-graph", "k-wiki", "xtask"] {
        let matched: Vec<&LockPackage> = packages
            .iter()
            .filter(|package| package.name.as_deref() == Some(name) && !package.source_seen)
            .collect();
        if matched.len() != 1 {
            return Err(());
        }
        spans.push(matched[0].version.clone().ok_or(())?);
    }
    Ok(spans)
}

fn recognize_candidate_lock(bytes: &[u8]) -> Result<Vec<String>, ()> {
    let packages = parse_lock_packages(bytes)?;
    let mut versions = Vec::new();
    for name in ["codebase-graph", "k-wiki", "xtask"] {
        let matched: Vec<&LockPackage> = packages
            .iter()
            .filter(|package| package.name.as_deref() == Some(name))
            .collect();
        if matched.len() != 1
            || matched[0].source_seen
            || matched[0].checksum_seen
            || matched[0].duplicate_key
        {
            return Err(());
        }
        versions.push(matched[0].version.as_ref().ok_or(())?.0.clone());
    }
    Ok(versions)
}

fn parse_lock_packages(bytes: &[u8]) -> Result<Vec<LockPackage>, ()> {
    let text = std::str::from_utf8(bytes).map_err(|_| ())?;
    if text
        .as_bytes()
        .windows(3)
        .any(|window| window == [39, 39, 39])
        || text.contains("\"\"\"")
        || text.contains('\r')
    {
        return Err(());
    }
    let mut packages = Vec::new();
    let mut current: Option<LockPackage> = None;
    let mut offset = 0;
    for raw_line in text.split_inclusive('\n') {
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let trimmed = line.trim();
        if trimmed == "[[package]]" {
            if let Some(package) = current.take() {
                packages.push(package);
            }
            current = Some(LockPackage::default());
            offset += raw_line.len();
            continue;
        }
        if trimmed.starts_with('[') {
            if parse_table(trimmed).is_none() {
                return Err(());
            }
            if let Some(package) = current.take() {
                packages.push(package);
            }
            offset += raw_line.len();
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            offset += raw_line.len();
            continue;
        }
        if let Some(package) = current.as_mut() {
            if let Some((key, value, value_offset)) = assignment(line, offset) {
                if !package.keys_seen.insert(key.to_string()) {
                    package.duplicate_key = true;
                }
                match key {
                    "name" => {
                        if package.name.is_some() {
                            return Err(());
                        }
                        package.name = Some(parse_plain(value)?);
                    }
                    "version" => {
                        if package.version.is_some() {
                            return Err(());
                        }
                        package.version = Some(parse_quoted(value, value_offset)?);
                    }
                    "source" => {
                        if package.source_seen {
                            return Err(());
                        }
                        package.source_seen = true;
                    }
                    "checksum" => package.checksum_seen = true,
                    _ => {}
                }
            }
        }
        offset += raw_line.len();
    }
    if let Some(package) = current {
        packages.push(package);
    }
    Ok(packages)
}

fn parse_plain(value: &str) -> Result<String, ()> {
    if value.contains('#') {
        return Err(());
    }
    let inner = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .ok_or(())?;
    if inner.is_empty() || inner.contains(['\\', '"']) {
        return Err(());
    }
    Ok(inner.to_string())
}

fn changelog_transition(
    base: &[u8],
    head: &[u8],
    old_version: &str,
    new_version: &str,
) -> Result<(), ()> {
    let base = std::str::from_utf8(base).map_err(|_| ())?;
    let head = std::str::from_utf8(head).map_err(|_| ())?;
    let base_headers = headers(base);
    let head_headers = headers(head);
    if base_headers.is_empty() || head_headers.len() < 2 {
        return Err(());
    }
    let (base_start, _) = base_headers[0];
    let (head_start, _) = head_headers[0];
    let new_heading = &head[head_start..head_headers[0].1];
    let old_heading = &base[base_start..base_headers[0].1];
    if base[..base_start] != head[..head_start]
        || heading_version(new_heading)? != new_version
        || heading_version(old_heading)? != old_version
        || heading_comparison(new_heading)? != format!("v{old_version}...v{new_version}")
    {
        return Err(());
    }
    let previous_start = head_headers[1].0;
    if base[base_start..] != head[previous_start..] {
        return Err(());
    }
    if head[head_headers[0].1..previous_start].trim().is_empty() {
        return Err(());
    }
    if head_headers[1..]
        .iter()
        .any(|(start, end)| header_title_version(&head[*start..*end]) == Some(new_version))
    {
        return Err(());
    }
    Ok(())
}

fn headers(text: &str) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.strip_suffix('\n').unwrap_or(line).starts_with("## [") {
            result.push((offset, offset + line.len()));
        }
        offset += line.len();
    }
    result
}

fn header_title_version(heading: &str) -> Option<&str> {
    let line = heading.lines().next()?;
    line.strip_prefix("## [")?
        .split_once(']')
        .map(|(version, _)| version)
}

fn heading_version(heading: &str) -> Result<&str, ()> {
    let line = heading.lines().next().ok_or(())?;
    let (version, suffix) = line
        .strip_prefix("## [")
        .and_then(|value| value.split_once("]("))
        .ok_or(())?;
    let (url, date) = suffix.split_once(") (").ok_or(())?;
    if !url.starts_with("https://github.com/rabii-chaarani/codebaseGraph/compare/")
        || !valid_date(date.strip_suffix(')').ok_or(())?)
    {
        return Err(());
    }
    parse_version(version).ok_or(())?;
    Ok(version)
}

fn heading_comparison(heading: &str) -> Result<&str, ()> {
    let line = heading.lines().next().ok_or(())?;
    let (_, suffix) = line
        .strip_prefix("## [")
        .and_then(|value| value.split_once("]("))
        .ok_or(())?;
    let (url, _) = suffix.split_once(") (").ok_or(())?;
    url.strip_prefix("https://github.com/rabii-chaarani/codebaseGraph/compare/")
        .ok_or(())
}

fn valid_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
    {
        return false;
    }
    let year = value[..4].parse::<u32>().ok();
    let month = value[5..7].parse::<u32>().ok();
    let day = value[8..10].parse::<u32>().ok();
    let (Some(year), Some(month), Some(day)) = (year, month, day) else {
        return false;
    };
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days_in_month).contains(&day)
}

fn parse_version(value: &str) -> Option<(u64, u64, u64)> {
    let mut parts = value.split('.');
    let parse = |part: &str| {
        if part.is_empty()
            || part.len() > 1 && part.starts_with('0')
            || !part.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        part.parse::<u64>().ok()
    };
    let result = (
        parse(parts.next()?)?,
        parse(parts.next()?)?,
        parse(parts.next()?)?,
    );
    if parts.next().is_some() {
        None
    } else {
        Some(result)
    }
}

#[cfg(test)]
mod tests;
