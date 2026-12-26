mod validation;

use super::{BackupRestoreRecord, FixedFileStamp};
use {
    crate::storage::maintenance::collection::journal::record,
    crate::storage::maintenance::collection::journal::CodecIssue,
};

impl BackupRestoreRecord {
    pub(crate) fn decode(b: &[u8; 512]) -> Result<Self, CodecIssue> {
        validation::check_layout(b)?;
        let id = |offset| record::read_identity(b, offset);
        Ok(Self {
            stage: b[8],
            source_epoch: record::read_u64(b, 16),
            root: id(24),
            shard: id(40),
            source: id(56),
            payload: FixedFileStamp::decode_checkpoint(b[72..152].try_into().unwrap())
                .map_err(|_| CodecIssue::Corrupt)?,
            digest: b[152..184].try_into().unwrap(),
            destination: id(184),
            operation: b[200..232].try_into().unwrap(),
            name: b[233..361].try_into().unwrap(),
            name_len: b[232],
        })
    }
}
