use super::super::terminal;
use super::{BoundJob, WorkResult};
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::legacy::generations_engine::{
    control_update, invalid, LegacyNativeWork, RootAction, FINISH,
};

mod inventory;

#[inline(never)]
pub(super) fn prepare(mut bound: BoundJob<'_, '_>) -> WorkResult {
    if bound.job.mode.is_direct() {
        return Err(invalid());
    }
    let control = &mut bound.verified.control;
    let directory = match RootedDirectory::open_readonly_root(
        &bound.job.member,
        control.source.member_identity(),
    ) {
        Ok(directory) => directory,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return terminal::finish(bound)
        }
        Err(error) => return Err(error.into()),
    };
    let controls = inventory::capture(&directory)?;
    control.stage = FINISH;
    let memory = bound.preparation.memory;
    let update = control_update(&bound.metadata, control, memory)?;
    let action = RootAction {
        metadata: bound.metadata,
        update,
        controls,
        held: std::array::from_fn(|_| None),
    };
    LegacyNativeWork::prepare_root(bound.job, action, memory)
}
