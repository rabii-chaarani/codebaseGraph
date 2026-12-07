use crate::storage::maintenance::collection::backup::{
    admission, FixedControlError, MutationGrant, RestoreControl,
};

use admission::CanonicalMutation;

use crate::storage::maintenance::collection::backup::preparation::ready::Handles;

mod plan;
mod scope;

pub(in crate::storage::maintenance::collection::backup) use plan::PreparedMutation;

pub(super) fn with_root(
    handles: &mut Handles,
    control: &RestoreControl,
    grant: &mut MutationGrant,
    cost: usize,
    apply: &mut impl FnMut(&CanonicalMutation<'_>, &mut MutationGrant) -> Result<(), FixedControlError>,
) -> Result<(), FixedControlError> {
    admission::with_prepared_canonical(
        &mut handles.canonical,
        grant,
        cost,
        &mut |mutation, grant| {
            scope::bind(&mut handles.metadata, control, mutation, grant)?;
            apply(mutation, grant)
        },
    )?;
    Ok(())
}
