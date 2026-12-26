use super::super::super::super::super::{invalid, staging::STAGING_ROW_BYTES};
use super::{FixedControlError, Kind, StagingProjectionBatch};

pub(super) fn batch(
    batch: &StagingProjectionBatch,
    kind: Kind,
    bytes: &mut [u8; 3072],
) -> Result<usize, FixedControlError> {
    match kind {
        Kind::StagingRows => Ok(rows(batch, bytes)),
        Kind::StagingPayload => {
            batch
                .certificate
                .ok_or_else(invalid)?
                .encode((&mut bytes[..768]).try_into().unwrap());
            Ok(768)
        }
        Kind::StagingCheckpoint => {
            batch
                .checkpoint
                .encode((&mut bytes[..768]).try_into().unwrap());
            Ok(768)
        }
        _ => Err(invalid()),
    }
}

fn rows(batch: &StagingProjectionBatch, bytes: &mut [u8; 3072]) -> usize {
    let mut length = 0;
    for row in batch.rows.iter().flatten() {
        row.encode(
            (&mut bytes[length..length + STAGING_ROW_BYTES])
                .try_into()
                .unwrap(),
        );
        length += STAGING_ROW_BYTES;
    }
    length
}
