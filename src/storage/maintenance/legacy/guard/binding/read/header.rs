use super::super::super::{
    binding::image::BINDING_BYTES, scope_kind::LegacyScopeKind, wire::checked,
};
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem};

pub(super) fn kind(bytes: &[u8; BINDING_BYTES]) -> Result<LegacyScopeKind, FixedControlError> {
    if &bytes[..8] != b"CGLGB001"
        || !checked(bytes)
        || bytes[9..16]
            .iter()
            .chain(&bytes[212..216])
            .chain(&bytes[744..992])
            .any(|byte| *byte != 0)
    {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    let kinds = [
        LegacyScopeKind::DefaultDirect,
        LegacyScopeKind::ManagedGeneration,
        LegacyScopeKind::NativeStaging,
        LegacyScopeKind::ManagedAdministration,
    ];
    kinds
        .get(usize::from(bytes[8]).wrapping_sub(1))
        .copied()
        .ok_or(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ))
}
