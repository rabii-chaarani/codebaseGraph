use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, LockMode};

use super::super::directory_identity;
use super::WorkspaceBirth;

mod select;

pub(super) fn verify(birth: &WorkspaceBirth<'_>) -> Result<Option<FileIdentity>, NativeError> {
    let Some(registry) = select::registry(birth)? else {
        return Ok(None);
    };
    let id = directory_identity(&registry)?;
    let path = birth.fresh.path();
    if path.parent().map(directory_identity).transpose()? != Some(id)
        || directory_identity(path)? != birth.fresh.identity()
        || !birth
            .owner
            .verifies(&path.join("lease.lock"), LockMode::Exclusive)?
    {
        return Ok(None);
    }
    Ok(Some(id))
}
