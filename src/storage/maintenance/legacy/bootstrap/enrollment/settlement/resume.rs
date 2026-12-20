use super::{
    binding::current, confirmation::before_accept, controls::SourceControls, facts::Accepted,
    observed::accept, setup::require_existing,
};
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::MutationGrant,
        legacy::bootstrap::{enrollment::permission::Permission, PreparedLegacyScope},
    },
};

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) fn read(
    prepared: &mut PreparedLegacyScope,
    controls: &SourceControls<'_>,
    permission: &Permission<'_>,
    grant: &mut MutationGrant,
) -> Result<Accepted, FixedControlError> {
    let binding = current(prepared, controls)?;
    before_accept(prepared, permission.confirmation.is_some(), grant)?;
    require_existing(prepared, controls, permission, binding, grant)?;
    accept(prepared, controls, permission, binding)
}
