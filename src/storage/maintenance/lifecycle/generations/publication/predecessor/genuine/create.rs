use std::io::Write;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generations::publication::successor::receipt::SuccessorReceipt;
use sha2::{Digest, Sha256};
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::name::FINAL_NAME,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::Final,
};

pub(super) fn write(
    old: &RootedDirectory,
    managed: FileIdentity,
    (generation, generation_len): ([u8; 128], u8),
    prior: FileIdentity,
    bytes: &[u8],
    successor: &SuccessorReceipt,
) -> Result<(), NativeError> {
    let file = old.create_new(FINAL_NAME)?;
    let record = Final {
        generation,
        generation_len,
        managed,
        directory: old.identity(),
        origin: prior,
        origin_digest: Sha256::digest(bytes).into(),
        receipt: file_identity(&file)?,
        successor: successor.directory,
        successor_origin: successor.origin,
        successor_id: successor.generation,
        successor_len: successor.generation_len,
        successor_digest: successor.digest,
    };
    let mut cursor = &file;
    cursor.write_all(&record.encode())?;
    file.sync_all()?;
    old.sync_namespace()?;
    Ok(())
}
