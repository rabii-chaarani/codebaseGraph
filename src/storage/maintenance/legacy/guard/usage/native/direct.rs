use super::super::super::scope_kind::LegacyScopeKind;
use super::super::primary;
use super::LegacyNativeUseGuard;
use crate::error::NativeError;
use std::path::Path;

pub(super) fn observe(
    database: &Path,
    parent: &Path,
) -> Result<Option<LegacyNativeUseGuard>, NativeError> {
    let Some((guard, observed)) = primary::observe(parent)? else {
        return Ok(None);
    };
    if observed.binding.kind != LegacyScopeKind::DefaultDirect
        || database.file_name().map(|name| name.as_encoded_bytes())
            != Some(&observed.binding.database[..observed.binding.database_len])
    {
        return Ok(None);
    }
    if !observed.record.permits_primary_use() {
        return Err(NativeError::InvalidInput(
            "legacy source is closed for maintenance; rebuild or recovery is required".into(),
        ));
    }
    Ok(Some(LegacyNativeUseGuard {
        use_guard: guard,
        database: database.to_owned(),
    }))
}
