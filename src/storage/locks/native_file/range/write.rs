mod position;

use std::fs::File;
use {
    crate::storage::locks::FixedControlError,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

pub(crate) fn write_fixed_range(
    file: &File,
    offset: u64,
    bytes: &[u8],
    grant: &MutationGrant,
) -> Result<(), FixedControlError> {
    let mut done = 0;
    while done < bytes.len() {
        grant.check_time()?;
        let at = offset
            .checked_add(done as u64)
            .ok_or(std::io::ErrorKind::InvalidInput)?;
        let n = position::write_at(file, &bytes[done..], at)?;
        if n == 0 {
            return Err(std::io::ErrorKind::WriteZero.into());
        }
        done += n;
    }
    grant.check_time()?;
    file.sync_all()?;
    Ok(())
}
