mod caches;

use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::{
    collection::budget::MutationGrant,
    legacy::{
        bootstrap::{checked_entry, enrollment::permission::claim::Claim, PreparedLegacyScope},
        guard::{invalid, LegacyScopeKind},
    },
};

pub(super) fn before_accept(
    prepared: &mut PreparedLegacyScope,
    has_confirmation: bool,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if prepared.location.kind != LegacyScopeKind::DefaultDirect || !has_confirmation {
        return Ok(());
    }
    let location = &prepared.location;
    let capture = &mut prepared.captured;
    let scratch = &mut capture.scratch;
    drop(checked_entry(
        &location.database,
        capture.entries[4],
        scratch,
        grant,
    )?);
    drop(checked_entry(
        &location.manifest,
        capture.entries[5],
        scratch,
        grant,
    )?);
    caches::verify(capture, grant)
}

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) fn before_close(
    prepared: &mut PreparedLegacyScope,
    confirmation: Option<&Claim<'_>>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let Some(confirmation) = confirmation else {
        return Ok(());
    };
    if confirmation.source != prepared.confirmation_source.as_ref() {
        return Err(invalid(Problem::Changed));
    }
    caches::verify(&mut prepared.captured, grant)
}
