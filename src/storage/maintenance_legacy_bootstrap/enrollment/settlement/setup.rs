use crate::storage::maintenance_legacy_bootstrap::{
    enrollment::permission::Permission, PreparedLegacyScope,
};
mod birth;
mod promotion;

use super::controls::SourceControls;

use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_guard::{invalid, Binding};

pub(super) fn require_existing(
    prepared: &mut PreparedLegacyScope,
    controls: &SourceControls<'_>,
    permission: &Permission<'_>,
    binding: Binding,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if controls.created {
        birth::publish(prepared, controls, permission, binding, grant)?;
        return Err(invalid(Problem::Busy));
    }
    if prepared.observation.is_none() {
        promotion::promote(prepared, controls, permission, grant)?;
        return Err(invalid(Problem::Busy));
    }
    Ok(())
}
