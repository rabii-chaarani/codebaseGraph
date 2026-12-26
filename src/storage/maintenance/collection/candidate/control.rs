mod decode;
mod encode;
mod idle;

pub(crate) use idle::idle_control_cursor;

use crate::storage::maintenance::collection::journal::RetirementLeaf;
use crate::storage::maintenance::{MaintenanceCursor, CURSOR_BYTES};

pub(in crate::storage::maintenance::collection::candidate) const CONTROL_BYTES: usize =
    8 + crate::storage::maintenance::collection::journal::RETIREMENT_FRAME_BYTES + CURSOR_BYTES;

pub(in crate::storage::maintenance::collection::candidate) struct Control {
    pub(in crate::storage::maintenance::collection::candidate) leaf: Option<RetirementLeaf>,
    pub(in crate::storage::maintenance::collection::candidate) cursor: MaintenanceCursor,
}
