use crate::storage::maintenance::legacy::association::{
    project_cache, CacheBinding, CacheRows, CleanupMemory, File, FileSource, FixedFileStamp,
    LegacyAssociationPreparation, LegacyIssue, ManifestRecord,
};

pub(super) fn scan(
    job: &LegacyAssociationPreparation,
    (file, stamp): (&File, FixedFileStamp),
    expected: ManifestRecord,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    rows: CacheRows<'_>,
) -> Result<[u8; 32], LegacyIssue> {
    let manifest = FileSource {
        file: &job.manifest,
        len: job.manifest_stamp.len(),
    };
    let binding = CacheBinding {
        file,
        stamp,
        key: expected.key,
        manifest: &manifest,
        expected,
        repository: job.repository.as_os_str().as_encoded_bytes(),
        label: job.repository.file_name().unwrap().as_encoded_bytes(),
    };
    project_cache(&binding, memory, cancel, rows)
}
