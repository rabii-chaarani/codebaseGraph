use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, FixedFileStamp, RootedDirectory};

use crate::storage::maintenance::lifecycle::generation_gate::files::record::read;
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::LegacyFinal,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::LEGACY_FINAL_NAME,
};

pub(crate) fn read_legacy_final(
    directory: &RootedDirectory,
    managed: FileIdentity,
) -> Result<(LegacyFinal, [u8; 1024], FixedFileStamp), NativeError> {
    let (_file, bytes, before) = read(directory, LEGACY_FINAL_NAME)?;
    let fact = LegacyFinal::decode(&bytes)
        .ok_or_else(|| NativeError::InvalidInput("legacy_generation_final_unknown".into()))?;
    if fact.managed != managed
        || fact.directory != directory.identity()
        || fact.receipt != before.identity()
    {
        return Err(NativeError::InvalidInput(
            "legacy_generation_final_changed".into(),
        ));
    }
    Ok((fact, bytes, before))
}
