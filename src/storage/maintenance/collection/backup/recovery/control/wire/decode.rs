use crate::storage::maintenance::collection::backup::{
    changed, BackupRestoreRecord, FixedControlError, FixedFileStamp, RetainedAssociationPrefix,
};

use super::{envelope, Bytes, RestoreControl};

mod optional;

impl RestoreControl {
    pub(in crate::storage::maintenance::collection::backup) fn decode(
        wire: &[u8],
    ) -> Result<Self, FixedControlError> {
        let wire: &Bytes = wire.try_into().map_err(|_| changed())?;
        envelope::require(wire)?;
        Ok(Self {
            cursor: wire[8..1113].try_into().unwrap(),
            record: BackupRestoreRecord::decode(wire[1120..1632].try_into().unwrap())
                .map_err(|_| changed())?,
            database: FixedFileStamp::decode_checkpoint(wire[1632..1712].try_into().unwrap())?,
            manifest: FixedFileStamp::decode_checkpoint(wire[1712..1792].try_into().unwrap())?,
            association: wire[1792..1824].try_into().unwrap(),
            epoch: u64::from_le_bytes(wire[1824..1832].try_into().unwrap()),
            source_receipt: optional::receipt(wire)?,
            prefix: optional::prefix(wire),
        })
    }
}
