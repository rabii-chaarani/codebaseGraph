use crate::storage::maintenance::collection::backup::{BackupRestoreRecord, RootedDirectory};

use crate::storage::maintenance::lifecycle::origin::OriginFacts;

pub(super) fn receipt(
    facts: &OriginFacts,
    source: &RootedDirectory,
    record: BackupRestoreRecord,
) -> bool {
    facts.directory_created
        && facts.directory == source.identity()
        && facts.payload == record.payload.identity()
        && facts.byte_len == record.payload.len()
        && facts.payload_sha256 == record.digest
}
