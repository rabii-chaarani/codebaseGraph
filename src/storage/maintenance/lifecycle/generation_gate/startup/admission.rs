use std::path::Path;

use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::generation_gate::startup::guard::GenerationStartupGuard;
use {
    crate::storage::maintenance::lifecycle::generation_gate::startup::check,
    crate::storage::maintenance::lifecycle::generation_gate::startup::locate,
};

mod lock;

pub(crate) fn before_native_open(
    database: &Path,
) -> Result<Option<GenerationStartupGuard>, NativeError> {
    let Some(location) = locate::locate(database)? else {
        return Ok(None);
    };
    let gate = lock::shared(
        &location.root,
        location.binding.gate,
        location.binding.nonce,
    )?;
    check::check(
        &location.root,
        location.binding.selector,
        location.binding.data,
        &location.binding.nonce,
        location.binding.parent,
        &location.parent_path,
        location.parent,
    )?;
    Ok(Some(GenerationStartupGuard { location, gate }))
}
