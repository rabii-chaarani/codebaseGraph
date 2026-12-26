use crate::storage::maintenance::legacy::association::{
    CleanupMemory, LegacyAssociationPreparation, LegacyCacheCertificate, LegacyIssue,
    ManifestRecord, ReferenceDomain,
};

mod artifact;
mod held;
mod project;
mod result;

pub(super) fn prepare(
    job: &LegacyAssociationPreparation,
    expected: ManifestRecord,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<LegacyCacheCertificate, LegacyIssue> {
    let key = expected.key;
    let held = held::Cache::open(job, key)?;
    let stamp = held.stamp;
    let raw = artifact::prove(&held.file, stamp, key, memory, cancel)?;
    let projection = project::prove(job, &held.file, stamp, expected, memory, cancel)?;
    let _current = held.reopen(job, key)?;
    job.current(domain, memory, cancel)?;
    result::certificate(key, stamp, raw, projection)
}
