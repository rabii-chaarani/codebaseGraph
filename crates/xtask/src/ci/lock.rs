mod candidate;
mod input;
mod package;
use super::Span;
pub(super) use candidate::recognize_candidate_lock;
pub(super) use input::parse_lock_packages;
use std::collections::BTreeSet;

const WORKSPACE_NAMES: [&str; 3] = ["codebase-graph", "k-wiki", "xtask"];

#[derive(Default)]
pub(super) struct LockPackage {
    pub(super) name: Option<String>,
    version: Option<(String, Span)>,
    source_seen: bool,
    checksum_seen: bool,
    duplicate_key: bool,
    keys_seen: BTreeSet<String>,
}

pub(super) fn recognize_lock(bytes: &[u8]) -> Result<Vec<(String, Span)>, ()> {
    let packages = parse_lock_packages(bytes)?;
    let mut spans = Vec::new();
    for name in WORKSPACE_NAMES {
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
