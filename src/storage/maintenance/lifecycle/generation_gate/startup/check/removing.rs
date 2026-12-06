use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};

use crate::storage::maintenance::lifecycle::generation_gate::gate::state::GateState;
use crate::storage::maintenance::lifecycle::generation_gate::names::directory::gen_name;

pub(super) fn require_open(
    root: &RootedDirectory,
    state: GateState,
    parent: FileIdentity,
) -> Result<(), NativeError> {
    if let GateState::Removing {
        generation,
        len,
        directory: closed,
        ..
    } = state
    {
        let (name, n) = gen_name(&generation, len)?;
        let current = root
            .open_directory_readonly(b"generations")?
            .open_directory_readonly(&name[..n]);
        if closed == parent
            || current
                .as_ref()
                .is_ok_and(|directory| directory.identity() == parent)
        {
            return Err(NativeError::InvalidInput(
                "managed_generation_retired_rebuild_required".into(),
            ));
        }
    }
    Ok(())
}
