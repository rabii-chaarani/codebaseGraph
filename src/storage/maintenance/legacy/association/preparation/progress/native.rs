use crate::storage::maintenance::legacy::association::{
    recognize_catalog, CleanupMemory, FileSource, LegacyAssociationPreparation, LegacyIssue,
};

pub(super) fn recognize(
    job: &LegacyAssociationPreparation,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<(), LegacyIssue> {
    let source = FileSource {
        file: &job.database,
        len: job.database_stamp.len(),
    };
    recognize_catalog(&source, memory, cancel)
}
