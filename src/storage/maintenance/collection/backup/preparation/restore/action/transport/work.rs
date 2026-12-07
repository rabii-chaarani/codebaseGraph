use super::Handles;
use crate::storage::maintenance::collection::backup::effects::admission::PreparedMutation;
use crate::storage::maintenance::collection::backup::preparation::outcome::boxed_effect;
use crate::storage::maintenance::collection::backup::{
    marker_wire, BackupAction, File, RootedDirectory,
};

use super::{Bound, Outcome, Request};

pub(super) fn prepare(
    request: &Request<'_>,
    handles: Handles,
    bound: Bound,
    source: RootedDirectory,
    payload: File,
) -> Outcome {
    let action = BackupAction::Restore(
        crate::storage::maintenance::collection::backup::effects::transport::Move {
            marker_wire: marker_wire(bound.control.record),
            admission: PreparedMutation {
                handles,
                control: bound.control,
            },
            database: bound.database,
            manifest: bound.manifest,
            source,
            payload,
        },
    );
    boxed_effect(action, request.memory)
}
