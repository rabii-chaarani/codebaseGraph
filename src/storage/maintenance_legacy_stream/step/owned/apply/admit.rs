use crate::storage::locks::{FixedControlError, FixedLockedFile};
use crate::storage::maintenance_admission::{
    with_private_metadata, with_reserved_private_metadata_owned_root, PrivateMetadataMutation,
};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_stream::step::PreparedLegacyStreamStep;

pub(super) fn apply(
    step: &mut PreparedLegacyStreamStep,
    root_use: Option<&FixedLockedFile>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let effects = step.effects();
    let mut apply = |mutation: &mut PrivateMetadataMutation<'_>, grant: &mut MutationGrant| {
        step.effect.apply(mutation, grant)?;
        mutation.publish_control(&step.control, grant)
    };
    if let Some(root_use) = root_use {
        with_reserved_private_metadata_owned_root(
            &mut step.metadata,
            root_use,
            grant,
            effects,
            &mut apply,
        )?;
    } else {
        with_private_metadata(&mut step.metadata, grant, effects, &mut apply)?;
    }
    Ok(())
}
