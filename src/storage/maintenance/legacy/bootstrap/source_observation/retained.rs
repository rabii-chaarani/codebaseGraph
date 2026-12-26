mod build;
mod capture;
mod read;
mod verify;

use crate::storage::locks::COORDINATION_HEADER_BYTES;
use crate::storage::maintenance::{
    collection::budget::{MemoryBox, MemoryReservation},
    legacy::guard::{Observation, PreparedSourceRecovery},
};
use std::fs::File;

/// The captured controls stay pinned until the next mutation rechecks the source.
pub(in crate::storage::maintenance::legacy::bootstrap) struct PreparedSourceObservation {
    pub(in crate::storage::maintenance::legacy::bootstrap) observed: MemoryBox<Observation>,
    pub(in crate::storage::maintenance::legacy::bootstrap) recovery:
        Option<MemoryBox<PreparedSourceRecovery>>,
    pins: Pins,
    headers: Headers,
    _floor: MemoryReservation,
}

struct Pins {
    state: File,
    gate: File,
    owner: File,
}

struct Headers {
    gate: [u8; COORDINATION_HEADER_BYTES],
    owner: [u8; COORDINATION_HEADER_BYTES],
}
