use crate::storage::maintenance::collection::backup::{marker_wire, MemoryBox, RestoreControl};

use super::{admission::PreparedMutation, Create};
use crate::storage::maintenance::collection::backup::preparation::ready::Handles;

pub(in crate::storage::maintenance::collection::backup) fn plan(
    handles: Handles,
    control: MemoryBox<RestoreControl>,
) -> Create {
    let marker_wire = marker_wire(control.record);
    Create {
        admission: PreparedMutation { handles, control },
        marker_wire,
        created: None,
    }
}
