// Keep preparation, publication and restoration on failure identical for both layouts.
// Each layout supplies effect::publish against its own closed source.
macro_rules! transition {
    ($scope:ident) => {
        use super::super::{plan, record, retain, take};
        use crate::storage::{
            locks::FixedControlError,
            maintenance::{
                collection::budget::{CleanupMemory, MutationGrant},
                legacy::{
                    bootstrap::{$scope, LegacySourceOwner},
                    guard::LegacyPhase,
                },
            },
        };

        pub(super) fn advance(
            prepared: &mut $scope,
            owner: &mut LegacySourceOwner,
            next: LegacyPhase,
            grant: &mut MutationGrant,
            memory: &CleanupMemory,
        ) -> Result<(), FixedControlError> {
            let updated = record::next(owner.record, next)?;
            let publication = take::prepared(&mut prepared.publication)?;
            let result = effect::publish(prepared, owner, &publication, updated, grant, memory);
            prepared.publication = Some(publication);
            retain::publication(owner, result?, updated)
        }
        impl $scope {
            pub(crate) fn prepare_transition(
                &mut self,
                owner: &LegacySourceOwner,
                next: LegacyPhase,
                memory: &CleanupMemory,
            ) -> Result<(), FixedControlError> {
                self.publication = Some(plan::prepare(owner, next, memory)?);
                Ok(())
            }
        }
    };
}

mod ordinary;
mod plan;
mod record;
use super::retain;
mod staging;
mod take;

pub(crate) use ordinary::begin_legacy_retirement;
#[cfg(test)]
pub(crate) use staging::abort_legacy_staging_preparation;
pub(crate) use staging::{
    begin_legacy_staging_retirement, finish_legacy_staging_cohort, reopen_completed_legacy_staging,
};
