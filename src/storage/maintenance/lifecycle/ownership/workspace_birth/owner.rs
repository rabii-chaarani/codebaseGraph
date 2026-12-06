use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;

use super::super::invalid;
use super::WorkspaceBirth;

pub(super) fn initialize(
    birth: &WorkspaceBirth<'_>,
) -> Result<(RootedDirectory, [u8; 32]), NativeError> {
    let anchor = RootedDirectory::open(birth.fresh.path(), birth.fresh.identity())?;
    let mut nonce = [0; 32];
    getrandom::fill(&mut nonce).map_err(|_| invalid("workspace entropy unavailable"))?;
    birth.owner.initialize_creation_incarnation(nonce)?;
    Ok((anchor, nonce))
}
