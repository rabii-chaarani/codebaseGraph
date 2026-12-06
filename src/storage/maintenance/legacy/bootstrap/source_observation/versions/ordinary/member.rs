use super::read::accepted;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;

pub(crate) fn observe_legacy_member_name(
    prepared: &mut PreparedLegacyScope,
    memory: &CleanupMemory,
) -> Result<Option<([u8; 128], u8)>, FixedControlError> {
    if prepared.location.kind != LegacyScopeKind::ManagedGeneration {
        return Ok(None);
    }
    let Some(accepted) = accepted(prepared, memory)? else {
        return Ok(None);
    };
    let (binding, record) = *accepted;
    if binding.kind != prepared.location.kind
        || binding.root != prepared.captured.entries[0].stamp.unwrap().identity()
        || record.member_len == 0
        || record.member_len > 128
    {
        return Ok(None);
    }
    Ok(Some((record.member_name, record.member_len as u8)))
}
