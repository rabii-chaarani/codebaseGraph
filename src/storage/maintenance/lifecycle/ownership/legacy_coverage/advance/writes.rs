mod acknowledge;
mod create;
mod fill;
mod seed;

use super::{Error, MutationGrant, PreparedLegacyCoverage};
use crate::storage::locks::{set_created_file_nonce, write_fixed_range, RootedDirectory};

fn sync_control(
    file: &std::fs::File,
    parent: &RootedDirectory,
    grant: &MutationGrant,
) -> Result<(), Error> {
    grant.check_time()?;
    file.sync_all()?;
    grant.check_time()?;
    parent.sync_namespace()?;
    Ok(())
}
