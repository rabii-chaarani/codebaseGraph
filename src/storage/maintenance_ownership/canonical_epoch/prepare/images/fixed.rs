use sha2::{Digest, Sha256};

use crate::storage::locks::{FixedControlError as Error, FixedControlProblem as Problem};

use super::super::super::super::{
    ReferenceEpochRecord, REFERENCE_EPOCH_MAGIC, REFERENCE_EPOCH_SIZE,
};

pub(super) fn encode(record: &ReferenceEpochRecord, bytes: &mut [u8]) -> Result<(), Error> {
    if bytes.len() != REFERENCE_EPOCH_SIZE {
        return Err(Error::Invalid(Problem::BufferTooSmall));
    }
    bytes.fill(0);
    let len = {
        let mut cursor = std::io::Cursor::new(&mut bytes[12..REFERENCE_EPOCH_SIZE - 32]);
        serde_json::to_writer(&mut cursor, record)
            .map_err(|_| Error::Invalid(Problem::InvalidRecord))?;
        cursor.position() as usize
    };
    bytes[..8].copy_from_slice(REFERENCE_EPOCH_MAGIC);
    bytes[8..12].copy_from_slice(&(len as u32).to_le_bytes());
    let checksum = Sha256::digest(&bytes[..REFERENCE_EPOCH_SIZE - 32]);
    bytes[REFERENCE_EPOCH_SIZE - 32..].copy_from_slice(&checksum);
    Ok(())
}
