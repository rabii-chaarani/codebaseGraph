use super::{binding::SourceBinding, BackupIssue};
use crate::storage::maintenance::collection::backup::RootedDirectory;

mod cache;
mod epoch;
mod payload;

pub(super) struct Verified {
    pub(super) root: RootedDirectory,
    pub(super) cache: cache::Directories,
    pub(super) payload: payload::VerifiedPayload,
}

pub(super) fn verify(binding: &SourceBinding<'_>) -> Result<Verified, BackupIssue> {
    epoch::before(binding)?;
    let root = RootedDirectory::open_readonly_root(
        binding.domain.artifact_root(),
        binding.source.association.artifact_root_identity(),
    )?;
    if !binding.source.association.matches(
        &binding.source.database,
        &binding.source.manifest,
        &root,
    ) {
        return Err(BackupIssue::Changed);
    }
    let cache = cache::open(&root, &binding.source.address)?;
    let payload = payload::verify(&cache.source, binding)?;
    epoch::after(binding, &root, &cache)?;
    Ok(Verified {
        root,
        cache,
        payload,
    })
}
