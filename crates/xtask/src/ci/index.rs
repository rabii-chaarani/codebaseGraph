mod record;
use super::git;
#[cfg(test)]
pub(super) use record::single_record;
use std::path::Path;

pub(super) fn verify_index_entry(
    root: &Path,
    expected_sha: &str,
    relative: &str,
    expected_mode: &str,
    expected_blob: &str,
) -> Result<(), String> {
    let pathspec = format!(":(literal){relative}");
    verify_stage(root, relative, &pathspec, expected_mode, expected_blob)?;
    let tree = read(
        root,
        ["ls-tree", "-z", expected_sha, "--", &pathspec],
        "could not verify committed metadata entry",
        relative,
    )?;
    record::verify(
        &tree,
        relative,
        "committed metadata entry",
        [expected_mode, "blob", expected_blob],
        "committed metadata entry differs from source identity",
    )
}

fn read(root: &Path, args: [&str; 5], error: &str, relative: &str) -> Result<Vec<u8>, String> {
    let output = git(root, args, 512).map_err(|_| format!("{error}: {relative}"))?;
    if !output.status.success() {
        return Err(format!("{error}: {relative}"));
    }
    Ok(output.stdout)
}

fn verify_stage(
    root: &Path,
    relative: &str,
    pathspec: &str,
    expected_mode: &str,
    expected_blob: &str,
) -> Result<(), String> {
    let index = read(
        root,
        ["ls-files", "--stage", "-z", "--", pathspec],
        "could not inspect required release metadata index",
        relative,
    )?;
    record::verify(
        &index,
        relative,
        "required release metadata index entry",
        [expected_mode, expected_blob, "0"],
        "source checkout index differs from --source-sha",
    )
}
