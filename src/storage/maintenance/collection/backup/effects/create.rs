use crate::storage::maintenance::collection::backup::{
    CreatedDestination, FixedControlError, MutationGrant,
};

use super::admission;

mod apply;
mod prepare;

pub(in crate::storage::maintenance::collection::backup) use prepare::plan;

pub(in crate::storage::maintenance::collection::backup) struct Create {
    pub(in crate::storage::maintenance::collection::backup) admission: admission::PreparedMutation,
    pub(in crate::storage::maintenance::collection::backup) marker_wire: [u8; 512],
    pub(in crate::storage::maintenance::collection::backup) created: Option<CreatedDestination>,
}

pub(super) fn advance(
    work: &mut Create,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let (plan, marker_wire, created) = (&mut work.admission, &work.marker_wire, &mut work.created);
    let control = &plan.control;
    let address = control.backup_address()?;
    let record = control.record;
    let mut observed = None;
    admission::with_root(
        &mut plan.handles,
        control,
        grant,
        30,
        &mut |mutation, grant| {
            observed = Some(apply::create(
                mutation,
                &address,
                record,
                marker_wire,
                grant,
            )?);
            Ok(())
        },
    )?;
    *created = observed;
    Ok(())
}
