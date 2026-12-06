use crate::storage::locks::{FixedControlError, FixedLockedFile};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::stream::step::PreparedLegacyStreamStep;
use {
    crate::storage::maintenance::lifecycle::admission::with_private_metadata,
    crate::storage::maintenance::lifecycle::admission::with_reserved_private_metadata_owned_root,
    crate::storage::maintenance::lifecycle::admission::PrivateMetadataMutation,
};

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
