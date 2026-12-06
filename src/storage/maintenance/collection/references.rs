//! Bounded current-manifest reachability facts.
mod issue;
mod parser;
mod prepare;
mod scan;

pub(crate) use self::issue::ReferenceIssue;
pub(crate) use self::parser::manifest_reference_context;
pub(crate) use self::prepare::{
    prepare_artifact_references, prepare_artifact_references_with_context,
};

use {
    crate::storage::locks::FixedFileStamp,
    crate::storage::maintenance::inspection::validation::Span,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ArtifactReferences {
    pub(crate) referenced: bool,
    pub(crate) complete: bool,
}

/// Exact decoded-token spans in one fully validated, unchanged manifest.
/// The caller retains/rechecks the actual bound manifest FD/name and original E.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ManifestReferenceContext {
    pub(crate) stamp: FixedFileStamp,
    pub(crate) path: Span,
    pub(crate) content_hash: Span,
    pub(crate) language: Span,
    pub(crate) partition_id: Span,
}

#[cfg(test)]
mod tests;
