mod coordination;

use super::prepare::prepare;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::legacy::bootstrap::enrollment::custody::use_guards::acquire,
    crate::storage::maintenance::legacy::bootstrap::enrollment::intake::Ready,
};
use {
    crate::storage::maintenance::legacy::bootstrap::enrollment::custody::use_guards::UseGuards,
    crate::storage::maintenance::legacy::bootstrap::enrollment::custody::Custody,
    crate::storage::maintenance::legacy::bootstrap::enrollment::settlement::facts::Accepted,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment::finish) struct Boundary {
    // Keep the reader-facing use guards ahead of the source writer and control locks.
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment::finish) guards: UseGuards,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment::finish) custody: Custody,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment::finish) accepted: Accepted,
}

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment::finish) fn open(
    prepared: &mut PreparedLegacyScope,
    ready: Ready<'_>,
    grant: &mut MutationGrant,
) -> Result<(Boundary, [u8; 32]), FixedControlError> {
    let Ready {
        mut custody,
        permission,
        accepted,
    } = ready;
    let guards = match custody.early.take() {
        Some(guards) => guards,
        None => acquire(prepared, &custody.directories, grant)?,
    };
    let mut boundary = Boundary {
        guards,
        custody,
        accepted,
    };
    prepare(prepared, &mut boundary, &permission, grant)?;
    let incarnation = coordination::initialize(prepared, &boundary.guards, grant)?;
    Ok((boundary, incarnation))
}
