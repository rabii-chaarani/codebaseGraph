use crate::storage::locks::{path_identity, FixedControlError, RootedDirectory};
use crate::storage::maintenance::legacy::generations_engine::invalid;
use crate::storage::maintenance::legacy::guard::ADMIN_STATE;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

// Presence is an advisory early exit only. Existing bytes still go through
// the complete rooted cohort observer before they can supply any permission.
#[inline(never)]
pub(in crate::storage::maintenance::legacy::generations_engine) fn root_cohort_control_exists(
    domain: &ReferenceDomain,
) -> Result<bool, FixedControlError> {
    let path = domain.artifact_root().parent().ok_or_else(invalid)?;
    let root =
        RootedDirectory::open_readonly_root(path, path_identity(path).map_err(|_| invalid())?)?;
    match root.open_readonly_file(ADMIN_STATE) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}
