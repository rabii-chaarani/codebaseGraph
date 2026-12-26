mod package;
mod reserve;

use super::super::{MemoryBox, MemoryReservation, PreparedTargetBinding};

pub(super) struct Ready {
    retained: MemoryBox<PreparedTargetBinding>,
    floor: MemoryReservation,
}
