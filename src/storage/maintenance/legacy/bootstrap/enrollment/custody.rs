mod acquire;
mod directories;
mod state;
pub(super) mod use_guards;
mod write;

use crate::storage::maintenance::collection::budget::MemoryReservation;
pub(super) use acquire::acquire;

pub(super) struct Custody {
    pub(super) state: state::State,
    pub(super) early: Option<use_guards::UseGuards>,
    pub(super) write: write::WriteGuards,
    pub(super) directories: directories::Directories,
    pub(super) floor: MemoryReservation,
}
