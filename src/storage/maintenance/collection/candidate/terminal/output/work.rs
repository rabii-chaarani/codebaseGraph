mod access;
pub(super) mod evidence;
pub(super) mod receipt;
mod recover;

use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace;
use evidence::Retirement;
use std::fs::File;

pub(in crate::storage::maintenance::collection::candidate) struct TerminalWork {
    pub(super) ready: MemoryBox<PreparedTerminalWorkspace>,
    pub(super) retirement: Retirement,
    pub(super) held_payload: Option<File>,
}
