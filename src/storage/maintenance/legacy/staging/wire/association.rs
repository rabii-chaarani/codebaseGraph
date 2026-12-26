mod access;
mod frame;

use super::super::ReplaySummary;
use crate::storage::locks::FileIdentity;

/// Complete source/schema/endpoint/support association facts. This is neither
/// legacy quiescence nor a mutation capability. A durable cohort prefix retains
/// the certificate set before the first leaf is retired.
#[derive(Clone, Copy)]
pub(crate) struct StagingAssociation {
    pub(in crate::storage::maintenance::legacy::staging) root: FileIdentity,
    pub(in crate::storage::maintenance::legacy::staging) repository: FileIdentity,
    pub(in crate::storage::maintenance::legacy::staging) source_context: [u8; 32],
    pub(in crate::storage::maintenance::legacy::staging) summary: ReplaySummary,
}
