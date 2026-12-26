use crate::storage::locks::{FileIdentity, FixedLockedFile};

use crate::storage::maintenance::lifecycle::generation_gate::gate::binding::GateBinding;

mod admission;
mod finish;
pub(super) mod grant;
mod removal;

pub(crate) use admission::admit_retirement_gate;

pub(crate) struct GenerationRetirementGate {
    _lock: FixedLockedFile,
    binding: GateBinding,
}

/// An actual empty-directory removal performed during the current call.
pub(crate) struct RemovedGeneration {
    _directory: FileIdentity,
}
