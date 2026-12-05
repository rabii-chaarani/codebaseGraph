use super::super::super::super::locks::read_coordination_incarnation;
use super::{before_native_open, LegacyNativeUseGuard};
use crate::error::NativeError;
use std::path::Path;

pub(crate) fn recheck_before_native(
    guard: Option<&LegacyNativeUseGuard>,
    database: &Path,
) -> Result<(), NativeError> {
    if let Some(guard) = guard {
        if guard.database != database
            || !guard.use_guard.gate.is_current()?
            || guard
                .use_guard
                .state_stamp
                .recheck(&guard.use_guard.state)
                .is_err()
            || read_coordination_incarnation(&guard.use_guard.gate_file()?)?
                != Some(guard.use_guard.nonce)
        {
            return Err(NativeError::InvalidInput(
                "legacy native source changed before open".into(),
            ));
        }
        Ok(())
    } else {
        let _temporary = before_native_open(database)?;
        Ok(())
    }
}
