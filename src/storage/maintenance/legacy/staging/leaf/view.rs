mod access;

use super::super::StagingRowWitness;
use crate::storage::locks::RootedDirectory;

/// This borrowed hot frame exists only while the actual closed-source gate and
/// retained source owner exclude producers for this exact incarnation/job.
pub(crate) struct StagingLeafMutation<'a> {
    pub(super) parent: &'a RootedDirectory,
    pub(super) leaf: &'a StagingRowWitness,
}
