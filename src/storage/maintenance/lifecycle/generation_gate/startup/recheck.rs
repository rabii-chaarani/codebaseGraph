use std::path::Path;

use crate::{
    error::NativeError,
    storage::maintenance::lifecycle::generation_gate::startup::{
        before_native_open, check, guard::GenerationStartupGuard,
    },
};

mod binding;

pub(crate) fn recheck_before_native(
    guard: Option<&GenerationStartupGuard>,
    database: &Path,
) -> Result<(), NativeError> {
    let Some(guard) = guard else {
        let new = before_native_open(database)?;
        drop(new);
        return Ok(());
    };
    binding::verify(guard)?;
    check::check(
        &guard.location.root,
        guard.location.binding.selector,
        guard.location.binding.data,
        &guard.location.binding.nonce,
        guard.location.binding.parent,
        &guard.location.parent_path,
        guard.location.parent,
    )
}
