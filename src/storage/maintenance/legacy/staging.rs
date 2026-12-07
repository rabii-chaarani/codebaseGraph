//! Bounded recognition of historical COPY/JSON staging without a DB/manifest.
//! Row/schema/source facts never authorize mutation or legacy enrollment.
mod association;
mod compare;
mod connector;
mod issue;
mod leaf;
mod profile;
mod projection;
mod replay;
mod scan;
mod source;
mod source_digest;

pub(crate) use association::associate_staging_bundle;
use compare::compare_ascii;
pub(crate) use issue::StagingIssue;
pub(crate) use leaf::{prepare_staging_leaf, PreparedStagingLeaf};
use profile::table_name;
use projection::STAGING_ROWS_PER_BATCH;
pub(crate) use projection::{StagingProjection, StagingProjectionBatch};
use replay::{replay_checked, summary::ReplaySummary};
pub(crate) use replay::{ReplayStagingCertificates, StagingReplayEvent};
use source::{file_stamp, recheck, Sequential, Source};
mod wire;

pub(crate) use profile::{staging_profile, StagingPayloadKind, StagingProfile};
#[cfg(test)]
use scan::validate_staging_payload;
use wire::extend_chain;
#[cfg(test)]
use wire::{finish, STAGING_CHECKPOINT_BYTES, STAGING_PAYLOAD_BYTES};
pub(crate) use wire::{
    StagingAssociation, StagingPayloadCertificate, StagingProjectionCheckpoint, StagingRowWitness,
    STAGING_ROW_BYTES,
};

#[cfg(test)]
use crate::storage::locks;
#[cfg(test)]
use crate::storage::locks::FileIdentity;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::CleanupMemory;
#[cfg(test)]
use std::fs::File;
#[cfg(test)]
use std::io;
use {
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
    crate::storage::maintenance::collection::json::TokenKind,
};
use {
    crate::storage::maintenance::inspection::validation,
    crate::storage::maintenance::inspection::validation::ByteSource,
    crate::storage::maintenance::inspection::validation::KeyEncoding,
    crate::storage::maintenance::inspection::validation::Span,
    crate::storage::maintenance::inspection::validation::ValidationIssue,
};

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::fixtures::{
    copy_public_orphan_staging_fixture, observe_accepted_staging_job, CopiedOrphanStagingFixture,
};
