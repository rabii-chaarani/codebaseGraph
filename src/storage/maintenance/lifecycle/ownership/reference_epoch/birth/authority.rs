use crate::error::NativeError;
use crate::storage::locks::{path_identity, LockMode};

use super::super::super::{invalid, ReferenceBirth};

mod creation;

pub(super) use creation::capture;

pub(super) fn verify(birth: &ReferenceBirth<'_>) -> Result<(), NativeError> {
    let ReferenceBirth {
        domain,
        fresh,
        writer,
    } = birth;
    if fresh.identity() != domain.scope.destination
        || path_identity(fresh.path())? != fresh.identity()
        || !domain.revalidate()?
        || !writer.verifies(&domain.writer_path, LockMode::Exclusive)?
    {
        return Err(invalid("reference_domain_creation_unverified"));
    }
    Ok(())
}
