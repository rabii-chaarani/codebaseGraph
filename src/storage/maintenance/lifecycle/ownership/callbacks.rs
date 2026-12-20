use super::CanonicalEpochAdvance;
use crate::storage::{
    locks::{FixedControlError, FixedControlScratch},
    maintenance::collection::budget::MutationGrant,
};

pub(in crate::storage) type Validate<'a> =
    dyn FnMut(&mut FixedControlScratch, &mut MutationGrant) -> Result<(), FixedControlError> + 'a;
pub(in crate::storage) type Apply<'a> =
    dyn FnMut(CanonicalEpochAdvance, &mut MutationGrant) -> Result<(), FixedControlError> + 'a;

pub(crate) struct Effects<'a> {
    pub(crate) entries: usize,
    pub(crate) validate: &'a mut Validate<'a>,
    pub(crate) apply: &'a mut Apply<'a>,
}
