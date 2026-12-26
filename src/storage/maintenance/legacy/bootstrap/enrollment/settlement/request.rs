use crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource;
use crate::storage::maintenance::legacy::bootstrap::enrollment::permission::claim::Claim;
pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) use crate::storage::maintenance::legacy::bootstrap::source_preparation::confirmation::digest;
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;

pub(super) fn generation(confirmation: Option<&Claim<'_>>, cohort: Option<&Claim<'_>>) -> u64 {
    confirmation.or(cohort).map_or(0, |claim| claim.generation)
}

pub(super) fn source(
    kind: LegacyScopeKind,
    confirmation: Option<&Claim<'_>>,
    cohort: Option<&Claim<'_>>,
) -> Option<LegacyConfirmationSource> {
    if matches!(
        kind,
        LegacyScopeKind::ManagedAdministration | LegacyScopeKind::DefaultDirect
    ) {
        return confirmation
            .and_then(|claim| claim.source)
            .or_else(|| cohort.and_then(|claim| claim.source))
            .copied();
    }
    None
}
