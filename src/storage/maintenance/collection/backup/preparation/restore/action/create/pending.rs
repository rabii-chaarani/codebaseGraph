use super::Handles;
use crate::storage::maintenance::collection::backup::effects::create::plan;
use crate::storage::maintenance::collection::backup::preparation::outcome::boxed_effect;
use crate::storage::maintenance::collection::backup::{
    changed, BackupAction, MemoryBox, RestoreControl, RootedDirectory,
};

use super::{Outcome, Request};

pub(super) fn prepare(
    request: &Request<'_>,
    handles: Handles,
    control: MemoryBox<RestoreControl>,
    source: &RootedDirectory,
) -> Outcome {
    if request.expected.counter() != control.epoch {
        return Err(changed());
    }
    control
        .record
        .payload
        .recheck(&source.open_readonly_file(b"partition.json")?)?;
    boxed_effect(BackupAction::Create(plan(handles, control)), request.memory)
}
