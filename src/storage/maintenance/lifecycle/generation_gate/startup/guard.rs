use std::path::PathBuf;

use crate::storage::locks::{FileIdentity, FixedLockedFile, RootedDirectory};

use crate::storage::maintenance::lifecycle::generation_gate::gate::binding::GateBinding;

pub(crate) struct GenerationStartupGuard {
    pub(super) location: Location,
    pub(super) gate: FixedLockedFile,
}

pub(super) struct Location {
    pub(super) root: RootedDirectory,
    pub(super) binding: GateBinding,
    pub(super) parent: FileIdentity,
    pub(super) parent_path: PathBuf,
}
