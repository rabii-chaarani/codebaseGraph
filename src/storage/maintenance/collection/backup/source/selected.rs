use crate::storage::maintenance::collection::backup::{
    BackupIssue, CleanupMemory, PreparedBackup, ReferenceDomain, ReferenceEpoch,
};

mod assemble;
mod binding;
mod proof;
mod request;

pub(crate) use request::BackupSource;

/// Certify the held source pair and selected cache before creating a backup plan.
pub(crate) fn prepare_backup(
    source: BackupSource,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<PreparedBackup, BackupIssue> {
    let floor = memory
        .reserve(std::mem::size_of::<PreparedBackup>() + 8192)
        .map_err(|_| BackupIssue::ResourceLimit)?;
    let binding = binding::SourceBinding {
        source: &source,
        domain,
        expected,
        memory,
        cancel,
    };
    let verified = proof::verify(&binding)?;
    Ok(assemble::prepared(source, expected, verified, floor))
}
