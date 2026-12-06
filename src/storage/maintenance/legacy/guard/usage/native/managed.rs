use super::super::super::scope_kind::LegacyScopeKind;
use super::super::primary;
use super::LegacyNativeUseGuard;
use crate::error::NativeError;
use std::path::Path;

pub(super) fn observe(
    database: &Path,
    parent: &Path,
) -> Result<Option<LegacyNativeUseGuard>, NativeError> {
    let Some(storage) = storage_root(database, parent) else {
        return Ok(None);
    };
    let Some((guard, observed)) = primary::observe(storage)? else {
        return Ok(None);
    };
    if observed.binding.kind != LegacyScopeKind::ManagedGeneration
        || observed.record.member_len == 0
        || parent.file_name().map(|n| n.as_encoded_bytes())
            != Some(&observed.record.member_name[..observed.record.member_len])
    {
        return Ok(None);
    }
    if !observed.record.permits_primary_use() {
        return Err(NativeError::InvalidInput(
            "legacy generation is closed for maintenance".into(),
        ));
    }
    Ok(Some(LegacyNativeUseGuard {
        use_guard: guard,
        database: database.to_owned(),
    }))
}

fn storage_root<'a>(database: &Path, parent: &'a Path) -> Option<&'a Path> {
    if database.file_name().is_none_or(|name| name != "graph.ldb") {
        return None;
    }
    parent
        .parent()
        .filter(|path| path.file_name().is_some_and(|name| name == "generations"))
        .and_then(Path::parent)
}
