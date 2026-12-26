mod admitted;
mod apply;
mod gate;
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MutationGrant},
        legacy::bootstrap::LegacySourceOwner,
    },
};

// Borrow the plan in place so the scope can update its disjoint scratch buffers.
macro_rules! recover_publication {
    ($scope:ty, |$this:ident, $plan:ident, $grant:ident, $owner:ident| $recover:block) => {
        impl $scope {
            pub(crate) fn recover_publication(
                &mut self,
                $owner: Option<&mut super::LegacySourceOwner>,
                $grant: &mut super::MutationGrant,
                memory: &super::CleanupMemory,
            ) -> Result<bool, super::FixedControlError> {
                let $this = self;
                let Some($plan) = $this
                    .observation
                    .as_ref()
                    .and_then(|o| o.recovery.as_deref())
                else {
                    return Ok(false);
                };
                let _floor = super::admitted::reserve(&mut $this.binding, memory, $grant)?;
                $recover
            }
        }
    };
}

mod refresh;
mod source;
mod staging;
