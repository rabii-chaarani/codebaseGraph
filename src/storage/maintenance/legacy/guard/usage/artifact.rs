use super::super::scope_kind::LegacyScopeKind;
use super::{primary::observe, LegacySourceUseGuard};
use crate::error::NativeError;
use std::path::Path;

pub(crate) fn before_artifact_producer(
    root: &Path,
) -> Result<Option<LegacySourceUseGuard>, NativeError> {
    let Some(parent) = root.parent() else {
        return Ok(None);
    };
    let Some((guard, observed)) = observe(parent)? else {
        return Ok(None);
    };
    if root.file_name().map(|n| n.as_encoded_bytes())
        != Some(&observed.binding.cache[..observed.binding.cache_len])
    {
        return Ok(None);
    }
    if !observed.record.permits_primary_use()
        && (observed.binding.kind == LegacyScopeKind::DefaultDirect || observed.record.freeze_cache)
    {
        return Err(NativeError::InvalidInput(
            "legacy source is closed for maintenance".into(),
        ));
    }
    if observed.binding.kind == LegacyScopeKind::ManagedGeneration {
        return Ok(None);
    }
    Ok(Some(guard))
}
