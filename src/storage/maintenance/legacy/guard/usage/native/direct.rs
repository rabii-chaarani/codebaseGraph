use super::super::super::scope_kind::LegacyScopeKind::DefaultDirect;
use super::super::primary;
use super::Path;

pub(super) fn observe(database: &Path, parent: &Path) -> super::GuardResult {
    let Some((guard, observed)) = primary::observe(parent)? else {
        return Ok(None);
    };
    if observed.binding.kind != DefaultDirect
        || database.file_name().map(|name| name.as_encoded_bytes())
            != Some(&observed.binding.database[..observed.binding.database_len])
    {
        return Ok(None);
    }
    super::permitted(
        database,
        guard,
        observed.record.permits_primary_use(),
        "legacy source is closed for maintenance; rebuild or recovery is required",
    )
}
