use crate::error::NativeError;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};

use crate::storage::maintenance_generation_gate::files::record::read;
use crate::storage::maintenance_generation_gate::receipts::final_record::format::{
    FINAL_BYTES, FINAL_NAME,
};
use crate::storage::maintenance_generation_gate::receipts::final_record::Final;
use crate::storage::maintenance_generation_gate::receipts::origin::format::ORIGIN_BYTES;
use crate::storage::maintenance_generation_gate::receipts::origin::model::Origin;

mod binding;

pub(crate) fn read_final(
    directory: &RootedDirectory,
    origin: Origin,
    origin_bytes: &[u8; ORIGIN_BYTES],
) -> Result<(Final, [u8; FINAL_BYTES], FixedFileStamp), NativeError> {
    let (_file, bytes, before) = read(directory, FINAL_NAME)?;
    let final_record = Final::decode(&bytes)
        .ok_or_else(|| NativeError::InvalidInput("generation_final_unknown".into()))?;
    binding::verify(&final_record, &origin, origin_bytes, before.identity())?;
    Ok((final_record, bytes, before))
}
