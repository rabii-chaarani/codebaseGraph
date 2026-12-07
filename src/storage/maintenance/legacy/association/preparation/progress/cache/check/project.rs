use crate::storage::maintenance::legacy::association::{
    CacheRows, CleanupMemory, File, FixedFileStamp, LegacyAssociationPreparation, LegacyIssue,
    LegacyProjectedFact, ManifestRecord,
};

mod entry;
mod facts;

pub(super) fn prove(
    job: &LegacyAssociationPreparation,
    file: &File,
    stamp: FixedFileStamp,
    expected: ManifestRecord,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<([u8; 32], [LegacyProjectedFact; 5]), LegacyIssue> {
    let mut facts = facts::Facts::new();
    let mut ordinal = 0;
    let rows = CacheRows {
        ordinal: &mut ordinal,
        emit: &mut |event| facts.push(expected.key, stamp, event),
    };
    let digest = entry::scan(job, (file, stamp), expected, memory, cancel, rows)?;
    Ok((digest, facts.complete()?))
}
