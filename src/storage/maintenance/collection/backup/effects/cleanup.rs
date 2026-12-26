use crate::storage::maintenance::collection::backup::{
    File, FixedControlError, FixedFileStamp, MemoryBox, MutationGrant, RootedDirectory,
};

use super::admission;

mod apply;
mod retained;

pub(in crate::storage::maintenance::collection::backup) struct Cleanup {
    pub(in crate::storage::maintenance::collection::backup) admission: admission::PreparedMutation,
    pub(in crate::storage::maintenance::collection::backup) restored: FixedFileStamp,
    pub(in crate::storage::maintenance::collection::backup) source: RootedDirectory,
    pub(in crate::storage::maintenance::collection::backup) receipt: Option<File>,
    pub(in crate::storage::maintenance::collection::backup) scratch: MemoryBox<[u8; 4096]>,
}

pub(super) fn advance(
    work: &mut Cleanup,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let Cleanup {
        admission: plan,
        restored,
        source,
        receipt,
        scratch,
    } = work;
    let control = &plan.control;
    let address = control.backup_address()?;
    let mut retained = retained::Source {
        source,
        receipt: receipt.as_ref(),
        scratch,
        restored: *restored,
    };
    admission::with_root(
        &mut plan.handles,
        control,
        grant,
        30,
        &mut |mutation, grant| apply::remove(mutation, &address, control, &mut retained, grant),
    )
}
