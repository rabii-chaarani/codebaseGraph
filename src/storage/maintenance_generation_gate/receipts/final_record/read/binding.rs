use crate::error::NativeError;
use crate::storage::locks::FileIdentity;

use crate::storage::maintenance_generation_gate::receipts::final_record::read::{
    Final, Origin, ORIGIN_BYTES,
};
use crate::storage::maintenance_generation_gate::wire::fingerprint::digest;

pub(super) fn verify(
    final_record: &Final,
    origin: &Origin,
    origin_bytes: &[u8; ORIGIN_BYTES],
    receipt: FileIdentity,
) -> Result<(), NativeError> {
    if final_record.directory != origin.directory
        || final_record.managed != origin.managed
        || final_record.generation != origin.generation
        || final_record.generation_len != origin.generation_len
        || final_record.origin != origin.receipt
        || final_record.origin_digest != digest(origin_bytes)
        || final_record.receipt != receipt
    {
        return Err(NativeError::InvalidInput(
            "generation_final_incarnation_changed".into(),
        ));
    }

    Ok(())
}
