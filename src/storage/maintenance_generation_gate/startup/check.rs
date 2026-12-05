use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{path_identity, FileIdentity, RootedDirectory};

use crate::storage::maintenance_generation_gate::gate::view::read_gate_state;
use crate::storage::maintenance_generation_gate::receipts::origin::scope::GenerationOriginScope;
use crate::storage::maintenance_generation_gate::startup::receipts;

mod removing;

pub(super) fn check(
    root: &RootedDirectory,
    selector: FileIdentity,
    slots: [FileIdentity; 2],
    nonce: &[u8; 32],
    expected_scope: GenerationOriginScope,
    parent_path: &Path,
    parent: FileIdentity,
) -> Result<(), NativeError> {
    if path_identity(parent_path)? != parent {
        return Err(NativeError::InvalidInput(
            "generation_startup_parent_changed".into(),
        ));
    }
    let directory = RootedDirectory::open_readonly_root(parent_path, parent)?;
    let (_, state) = read_gate_state(root, selector, slots, nonce)?;
    removing::require_open(root, state, parent)?;
    receipts::require_open(&directory, root.identity(), |scope| scope == expected_scope)
}
