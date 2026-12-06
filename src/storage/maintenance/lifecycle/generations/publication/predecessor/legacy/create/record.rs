use std::fs::File;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generations::publication::locks::read;
use crate::storage::maintenance::lifecycle::generations::publication::successor::Successor;
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::LegacyClosedFile,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::LegacyFinal,
};

pub(super) struct Prior<'a> {
    pub(super) identity: ([u8; 128], u8),
    pub(super) managed: FileIdentity,
    pub(super) directory: &'a RootedDirectory,
    pub(super) file: &'a File,
    pub(super) payloads: [LegacyClosedFile; 2],
    pub(super) operation: [u8; 32],
}

pub(super) fn prepare(prior: Prior<'_>, successor: &Successor) -> Result<LegacyFinal, NativeError> {
    let receipt = file_identity(prior.file)?;
    let controlled = read(prior.directory)?;
    let [database, manifest] = prior.payloads;
    let (generation, generation_len) = prior.identity;
    Ok(LegacyFinal {
        generation,
        generation_len,
        managed: prior.managed,
        receipt,
        database,
        manifest,
        operation: prior.operation,
        successor_id: successor.receipt.generation,
        successor_len: successor.receipt.generation_len,
        scope: successor.owner.scope(),
        writer: successor.owner.writer(),
        directory: prior.directory.identity(),
        lease: controlled.lease,
        family: controlled.family,
        resource: controlled.resource,
        manifest_resource: controlled.manifest,
        successor: successor.receipt.directory,
        successor_origin: successor.receipt.origin,
        successor_digest: successor.receipt.digest,
        native_lock: controlled.native,
    })
}
