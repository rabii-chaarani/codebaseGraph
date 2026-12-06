use std::fs::File;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::error::invalid;
use crate::storage::maintenance::lifecycle::generations::publication::locks::read;
use crate::storage::maintenance::lifecycle::generations::publication::scope::Publisher;
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::count::PAYLOADS,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::model::Origin,
};

pub(super) fn prepare(
    directory: &RootedDirectory,
    managed: FileIdentity,
    (generation, generation_len): ([u8; 128], u8),
    publisher: Publisher<'_>,
    file: &File,
) -> Result<Origin, NativeError> {
    let receipt = file_identity(file)?;
    let mut operation = [0; 32];
    getrandom::fill(&mut operation)
        .map_err(|_| invalid("generation_origin_entropy_unavailable"))?;
    let writer = publisher.writer_identity()?;
    let controlled = read(directory)?;
    Ok(Origin {
        generation,
        generation_len,
        scope: publisher.scope,
        managed,
        writer,
        receipt,
        operation,
        directory: directory.identity(),
        lease: controlled.lease,
        family: controlled.family,
        resource: controlled.resource,
        manifest_resource: controlled.manifest,
        native_lock: controlled.native,
        leaves: [None; PAYLOADS],
    })
}
