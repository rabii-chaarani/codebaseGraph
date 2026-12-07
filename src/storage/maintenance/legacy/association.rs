//! Controlled historical association facts. These never enroll a root or grant
//! Ready, publication, migration, native-open, restoration or deletion authority.
use crate::storage::maintenance::collection::json::MaintenanceJsonReader;
use crate::storage::maintenance::inspection::file_source::FileSource;
use crate::storage::maintenance::inspection::native_projection::NativeStringLocator;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use {
    crate::storage::locks::FileIdentity, crate::storage::locks::FixedControlKind,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};
use {
    crate::storage::maintenance::inspection::validation,
    crate::storage::maintenance::inspection::validation::ByteSource,
    crate::storage::maintenance::inspection::validation::KeyEncoding,
    crate::storage::maintenance::inspection::validation::ReplayWitnesses,
    crate::storage::maintenance::inspection::validation::Span,
    crate::storage::maintenance::inspection::validation::ValidationIssue,
    crate::storage::maintenance::inspection::validation::WitnessEvent,
};
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

mod cache;
mod catalog;
mod issue;
mod manifest;
mod preparation;
mod result;
mod scanner;
mod wire;
mod witness;

#[cfg(test)]
use crate::storage::maintenance::inspection::native_projection::NativeCatalogEvent;
use cache::{
    address::{backup_name, hex},
    digest::file_digest,
    projection::{project_cache, Binding as CacheBinding, Rows as CacheRows},
    source::open_cache,
};
use catalog::recognize_catalog;
#[cfg(test)]
use catalog::schema::{endpoints::ENDPOINTS, tables::TABLE_NAMES};
pub(crate) use catalog::staging_endpoint_allowed;
use issue::{fixed, native_error, validation_error};
use manifest::{cursor::ManifestCursor, project_manifest};
use scanner::position::{
    compare::{json_literal, same_json},
    raw::raw_equal,
    span::span,
};
use scanner::selected::identifiers::id_bytes;
use wire::certificate::chain_certificate;
use wire::checkpoint::context_digest;
#[cfg(test)]
use wire::{integer::put_u64, integrity::checksum};
use witness::Witnesses;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LegacyIssue {
    Resource(ResourceLimit),
    Io(io::ErrorKind),
    Unknown,
    Changed,
    Cancelled,
}
struct Slice<'a>(&'a [u8]);

struct Window<'a> {
    file: &'a File,
    at: u64,
    end: u64,
    prefix: bool,
}

struct Scanner<'a> {
    source: &'a dyn ByteSource,
    reader: MaintenanceJsonReader<Window<'a>>,
    memory: &'a CleanupMemory,
    cancel: &'a dyn Fn() -> bool,
    base: u64,
}

#[derive(Debug, Clone, Copy, Default)]
struct ManifestRecord {
    path: Span,
    hash: Span,
    language: Span,
    partition: Span,
    key: [u8; 32],
    nodes: u64,
    edges: u64,
}

#[derive(Clone, Copy)]
struct BackupCache {
    key: [u8; 32],
    name: [u8; 128],
    len: u8,
    directory: FileIdentity,
    stamp: FixedFileStamp,
}
#[derive(Clone, Copy)]
enum WitnessKey {
    Cache {
        key: [u8; 32],
        stamp: FixedFileStamp,
        span: Span,
    },
    Native {
        locator: NativeStringLocator,
        span: Span,
        json: bool,
    },
}
/// Exact prepared facts for the selected historical profile. Cache certificate
/// covers only the manifest's required payloads; it does NOT adopt unreferenced
/// or unknown children of the cache root. The caller retains those separately.
pub(crate) struct LegacyAssociation {
    database: FixedFileStamp,
    manifest: FixedFileStamp,
    artifact_root: FileIdentity,
    backup: Option<BackupCache>,
    backup_loader_usable: Option<bool>,
    expected: ReferenceEpoch,
    cache_certificate: [u8; 32],
    #[cfg(test)]
    cache_count: u64,
    #[cfg(test)]
    cache_loader_usable: bool,
    _floor: MemoryReservation,
}
pub(crate) enum LegacyProgress {
    Pending,
    CacheValidated(LegacyCacheCertificate),
    Complete(LegacyAssociation),
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Catalog,
    Caches,
    Join,
    Done,
}
/// One job stays on its joined preparation thread: RootedDirectory is an
/// actual readonly anchor and intentionally !Send. No authority is retained.
pub(crate) struct LegacyAssociationPreparation {
    database: File,
    manifest: File,
    artifact_root: RootedDirectory,
    backup: Option<BackupCache>,
    artifact_root_path: PathBuf,
    repository: PathBuf,
    repository_identity: FileIdentity,
    expected: ReferenceEpoch,
    database_stamp: FixedFileStamp,
    manifest_stamp: FixedFileStamp,
    files: Span,
    cursor: Option<ManifestCursor>,
    stage: Stage,
    database_sha256: [u8; 32],
    manifest_sha256: [u8; 32],
    certificate: [u8; 32],
    pending: Option<LegacyCacheCertificate>,
    resume_validation: bool,
    closed_source_authorized: bool,
    cache_count: u64,
    cache_loader_usable: bool,
    _floor: MemoryReservation,
}
#[cfg(test)]
mod tests;

pub(crate) const LEGACY_CERTIFICATE_BYTES: usize = 768;
pub(crate) const LEGACY_CHECKPOINT_BYTES: usize = 2048;
#[derive(Clone, Copy)]
struct LegacyProjectedFact {
    domain: u64,
    ordinal: u64,
    fields: [Span; 5],
}
/// An opaque fixed batch produced only after one complete actual cache check.
/// Its bytes must be published by the caller's genuine scoped private journal.
#[derive(Clone, Copy)]
pub(crate) struct LegacyCacheCertificate {
    key: [u8; 32],
    stamp: FixedFileStamp,
    digest: [u8; 32],
    facts: [LegacyProjectedFact; 5],
    rows: u64,
    loader_usable: bool,
}
/// Implemented by the scoped private publisher. Replay only committed complete
/// certificate frames bound to this exact checkpoint/source incarnation.
pub(crate) trait ReplayLegacyCertificates {
    fn replay(
        &self,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(LegacyCacheCertificate) -> Result<(), LegacyIssue>,
    ) -> Result<(), LegacyIssue>;
}
#[cfg(test)]
struct NoCertificates;
#[cfg(test)]
impl ReplayLegacyCertificates for NoCertificates {
    fn replay(
        &self,
        _: &CleanupMemory,
        _: &mut dyn FnMut(LegacyCacheCertificate) -> Result<(), LegacyIssue>,
    ) -> Result<(), LegacyIssue> {
        Err(LegacyIssue::Unknown)
    }
}

/// Checksum-protected progress facts only. Publication and recoverable selection
/// of these bytes belong to the existing scoped journal, never this codec.
pub(crate) struct LegacyCheckpoint {
    expected: ReferenceEpoch,
    database: FixedFileStamp,
    manifest: FixedFileStamp,
    cache_root: FileIdentity,
    backup: Option<BackupCache>,
    repository_identity: FileIdentity,
    context: [u8; 32],
    files: Span,
    next: u64,
    previous: Option<Span>,
    count: u64,
    chain: [u8; 32],
    database_sha256: [u8; 32],
    manifest_sha256: [u8; 32],
    loader_usable: bool,
    stage: Stage,
}
#[cfg(test)]
#[path = "association/tests/checkpoint_tests.rs"]
mod checkpoint_tests;
#[derive(Default)]
pub(crate) struct SelectedBackupAssociationState {
    pub(in crate::storage) job: Option<
        crate::storage::maintenance::collection::budget::MemoryBox<LegacyAssociationPreparation>,
    >,
    pub(in crate::storage) transport:
        Option<crate::storage::maintenance::legacy::stream::AssociationTransportState>,
}
