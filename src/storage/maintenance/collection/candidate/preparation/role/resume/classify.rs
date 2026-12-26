use crate::storage::maintenance::collection::{backup, generation_engine};
use crate::storage::maintenance::legacy::engine;

pub(super) enum Resume {
    Backup,
    Legacy,
    Generation,
    Other,
}

pub(super) fn classify(payload: &[u8]) -> Resume {
    if backup::is_backup_payload(payload) {
        Resume::Backup
    } else if engine::is_legacy_payload(payload) {
        Resume::Legacy
    } else if generation_engine::is_generation_payload(payload) {
        Resume::Generation
    } else {
        Resume::Other
    }
}
