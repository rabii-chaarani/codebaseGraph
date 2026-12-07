mod connector;
mod edge;
mod event;
mod node;
mod row;

use super::super::super::StagingRowWitness;
use super::super::super::ValidationIssue;
use super::keys::{StagingField, StagingKey};
use crate::storage::maintenance::inspection::validation::WitnessEvent;

pub(super) type Emit<'a> = dyn FnMut(WitnessEvent<StagingKey>) -> Result<(), ValidationIssue> + 'a;

struct RowEvent<'a, 'emit> {
    row: &'a StagingRowWitness,
    emit: &'a mut Emit<'emit>,
}
