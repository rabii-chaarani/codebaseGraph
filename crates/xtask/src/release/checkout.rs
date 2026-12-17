use super::ReleaseMetadata;
use std::{path::Path, process::Command};

pub(super) fn verify_head(root: &Path, sha: &str) -> Result<(), String> {
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .map_err(|e| e.to_string())?;
    if !head.status.success() || String::from_utf8_lossy(&head.stdout).trim() != sha {
        return Err("release metadata checkout does not match the verified CI SHA".into());
    }
    Ok(())
}

pub(super) fn read_metadata(root: &Path, sha: &str) -> Result<ReleaseMetadata, String> {
    crate::ci::verify_checkout(root, sha)?;
    let candidate = crate::ci::validate_release_candidate(root, None)?;
    let tag_name = format!("v{}", candidate.version);
    Ok(ReleaseMetadata {
        source_sha: sha.into(),
        version: candidate.version,
        tag_name,
        notes: candidate.notes,
    })
}

pub(super) fn verify_candidate_version(source_dir: &Path, version: &str) -> Result<(), String> {
    let candidate = crate::ci::validate_release_candidate(source_dir, Some(version))?;
    if candidate.version != version {
        return Err("selected source version does not match the requested tag".to_string());
    }

    Ok(())
}
