use crate::storage::maintenance_admission::LegacyConfirmationSource;
use crate::storage::maintenance_legacy_bootstrap::{
    enrollment::permission::claim::Claim,
};
pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) use crate::storage::maintenance_legacy_bootstrap::source_preparation::confirmation::digest;
use crate::storage::maintenance_legacy_guard::LegacyScopeKind;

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
