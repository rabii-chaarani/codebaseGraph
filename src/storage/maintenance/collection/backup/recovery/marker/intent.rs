use crate::storage::maintenance::collection::backup::{BackupRestoreRecord, FileIdentity};

pub(in crate::storage::maintenance::collection::backup) fn marker_wire(
    record: BackupRestoreRecord,
) -> [u8; 512] {
    // The pre-mkdir intent remains the immutable creation marker even when
    // later control records carry the actual new destination identity.
    let mut intent = record;
    intent.stage = 1;
    intent.destination = FileIdentity::from_fixed_words(0, 0);
    intent.encode()
}
