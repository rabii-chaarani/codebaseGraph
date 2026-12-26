use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::MaintenanceCursor;

mod prepare;
mod receipt;
mod removal;

pub(super) use prepare::build;
pub(super) use removal::observe;

pub(in crate::storage::maintenance::collection::generation_engine::plan) struct CompletionEvidence<
    'a,
> {
    pub(in crate::storage::maintenance::collection::generation_engine::plan) managed: FileIdentity,
    pub(in crate::storage::maintenance::collection::generation_engine::plan) removed: FileIdentity,
    pub(in crate::storage::maintenance::collection::generation_engine::plan) proof_digest: [u8; 32],
    pub(in crate::storage::maintenance::collection::generation_engine::plan) cursor:
        &'a MaintenanceCursor,
}
