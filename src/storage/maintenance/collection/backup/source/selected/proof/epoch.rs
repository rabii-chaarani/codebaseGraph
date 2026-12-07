use super::{cache, BackupIssue, RootedDirectory, SourceBinding};
use crate::storage::maintenance::collection::backup::expected_reference_current;

pub(super) fn before(binding: &SourceBinding<'_>) -> Result<(), BackupIssue> {
    if (binding.cancel)() {
        return Err(BackupIssue::Cancelled);
    }
    if binding.source.association.source_epoch() != binding.expected {
        return Err(BackupIssue::Changed);
    }
    require_current(binding)
}

pub(super) fn after(
    binding: &SourceBinding<'_>,
    root: &RootedDirectory,
    directories: &cache::Directories,
) -> Result<(), BackupIssue> {
    if (binding.cancel)() {
        return Err(BackupIssue::Cancelled);
    }
    cache::require_current(directories, &binding.source.address)?;
    if !binding
        .source
        .association
        .matches(&binding.source.database, &binding.source.manifest, root)
    {
        return Err(BackupIssue::Changed);
    }
    require_current(binding)
}

fn require_current(binding: &SourceBinding<'_>) -> Result<(), BackupIssue> {
    if !expected_reference_current(binding.domain, binding.expected, binding.memory)
        .map_err(|_| BackupIssue::Changed)?
    {
        return Err(BackupIssue::Changed);
    }
    Ok(())
}
