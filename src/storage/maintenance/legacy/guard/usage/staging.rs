mod address;
mod gate;
mod state;

use crate::error::NativeError;
use std::fs::File;
use std::path::Path;
use {
    crate::storage::locks::path_identity, crate::storage::locks::LockedFile,
    crate::storage::locks::RootedDirectory,
};

/// The ordinary staging producer retains this Shared kernel lease through the
/// last native COPY reader and disposal of its staged result.
#[derive(Debug)]
pub(crate) struct LegacyStagingProducerGuard {
    _gate: LockedFile,
    _root: File,
}

pub(crate) fn before_staging_producer(
    path: &Path,
) -> Result<Option<LegacyStagingProducerGuard>, NativeError> {
    let Some(state_path) = address::root(path) else {
        return Ok(None);
    };
    let root = RootedDirectory::open_readonly_root(state_path, path_identity(state_path)?)?;
    let gate = gate::share(&root, state_path)?;
    if !gate.is_current()? {
        return Err(NativeError::InvalidInput(
            "legacy staging gate changed".into(),
        ));
    }
    state::verify(&root, &gate)?;
    Ok(Some(LegacyStagingProducerGuard {
        _gate: gate,
        _root: root.pin_handle()?,
    }))
}
