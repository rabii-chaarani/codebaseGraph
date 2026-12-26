use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::retirement::GenerationRetirementGate;

mod acquire;

pub(super) struct Site {
    pub(super) directory: Option<RootedDirectory>,
    pub(super) gate: GenerationRetirementGate,
    _writer: FixedLockedFile,
    pub(super) root: RootedDirectory,
}
