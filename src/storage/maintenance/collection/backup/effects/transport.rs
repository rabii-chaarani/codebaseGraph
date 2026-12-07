use crate::storage::maintenance::collection::backup::{
    File, FixedControlError, MutationGrant, RootedDirectory,
};

use super::admission;

mod apply;
mod source;

pub(in crate::storage::maintenance::collection::backup) struct Move {
    pub(in crate::storage::maintenance::collection::backup) admission: admission::PreparedMutation,
    pub(in crate::storage::maintenance::collection::backup) database: File,
    pub(in crate::storage::maintenance::collection::backup) manifest: File,
    pub(in crate::storage::maintenance::collection::backup) source: RootedDirectory,
    pub(in crate::storage::maintenance::collection::backup) payload: File,
    pub(in crate::storage::maintenance::collection::backup) marker_wire: [u8; 512],
}

pub(super) fn advance(work: &mut Move, grant: &mut MutationGrant) -> Result<(), FixedControlError> {
    let Move {
        admission: plan,
        database,
        manifest,
        source,
        payload,
        marker_wire,
    } = work;
    let control = &plan.control;
    let address = control.backup_address()?;
    let held = source::Held {
        database,
        manifest,
        source,
        payload,
        marker_wire,
    };
    admission::with_root(
        &mut plan.handles,
        control,
        grant,
        32,
        &mut |mutation, grant| apply::move_payload(mutation, &address, control, &held, grant),
    )
}
