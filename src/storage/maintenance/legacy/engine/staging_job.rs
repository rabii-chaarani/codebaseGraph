mod continuation;
mod errors;
mod metadata;
mod operation;
mod prepare;
mod projection;
mod retire;
mod state;
mod work;

pub(in crate::storage::maintenance::legacy::engine) use metadata::slot::observe_slot;
pub(crate) use metadata::{staging_metadata, staging_origin};
pub(super) use prepare::prepare;
#[cfg(test)]
pub(super) use projection::test_next_staging_payload as next_staging_payload;
pub(crate) use retire::{LegacyStagingCohortDone, LegacyStagingCohortLeaf};
pub(super) use state::StagingJob;
pub(super) use work::StagingWork;
