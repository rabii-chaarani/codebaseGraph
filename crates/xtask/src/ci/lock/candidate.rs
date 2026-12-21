use super::{parse_lock_packages, LockPackage, WORKSPACE_NAMES};

pub(in crate::ci) fn recognize_candidate_lock(bytes: &[u8]) -> Result<Vec<String>, ()> {
    let packages = parse_lock_packages(bytes)?;
    let mut versions = Vec::new();
    for name in WORKSPACE_NAMES {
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
