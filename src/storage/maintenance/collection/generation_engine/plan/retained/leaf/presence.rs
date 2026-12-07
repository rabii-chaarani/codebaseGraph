use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::source::FinalSource;
use std::io::ErrorKind;

use crate::storage::locks::{FileIdentity, FixedControlError, RootedDirectory};
use crate::storage::maintenance::inspection::projection::BoundConfiguration;
use crate::storage::maintenance::lifecycle::generation_gate::files::generation::open_generation;

use super::super::super::super::errors::changed;

const PAYLOAD_NAMES: [&[u8]; 12] = [
    b"graph.ldb",
    b"manifest.json",
    b"metadata.json",
    b"READY",
    b"graph.ldb.wal",
    b"graph.ldb.tmp",
    b"graph.ldb.search.meta.json",
    b"graph.ldb.search.lexicon.bin",
    b"graph.ldb.search.postings.bin",
    b"graph.ldb.search.doc_lengths.bin",
    b"graph.ldb.search.documents.bin",
    b"graph.ldb.search.document_offsets.bin",
];

pub(super) fn exists(
    managed: &RootedDirectory,
    tombstone: &[u8; 73],
) -> Result<bool, FixedControlError> {
    match managed.open_readonly_file(tombstone) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

pub(in super::super) struct SourceGeneration {
    pub(in super::super) managed: FileIdentity,
    pub(in super::super) generation: [u8; 128],
    pub(in super::super) generation_len: u8,
    pub(in super::super) directory: FileIdentity,
}

impl SourceGeneration {
    pub(in super::super) fn from_final_source(source: FinalSource) -> Self {
        Self {
            managed: source.managed,
            generation: source.generation,
            generation_len: source.generation_len,
            directory: source.directory,
        }
    }
}

pub(super) fn verify_unlinked(
    managed: &RootedDirectory,
    origin: &SourceGeneration,
    selected: u8,
) -> Result<RootedDirectory, FixedControlError> {
    // A durable observation of our exact detached incarnation precedes
    // unlink. A crash after unlink can therefore advance only this item.
    let source = open_generation(managed, &origin.generation, origin.generation_len)
        .map_err(|_| changed())?;
    if source.identity() != origin.directory {
        return Err(changed());
    }
    match source.open_readonly_file(PAYLOAD_NAMES[usize::from(selected)]) {
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        _ => return Err(changed()),
    }

    Ok(source)
}

mod observe;

pub(in crate::storage::maintenance::collection::generation_engine::plan::retained::leaf) use observe::observe;

pub(super) struct LeafSite {
    pub(super) managed: RootedDirectory,
    _binding: BoundConfiguration,
    pub(super) detached: bool,
}
