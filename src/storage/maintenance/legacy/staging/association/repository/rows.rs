use super::super::super::{file_stamp, staging_profile, RootedDirectory, StagingIssue};
use std::io;

pub(in crate::storage::maintenance::legacy::staging::association) fn known_payload_count(
    root: &RootedDirectory,
    cancel: &dyn Fn() -> bool,
) -> Result<u64, StagingIssue> {
    let mut count = 0u64;
    let mut scratch = [0; 4096];
    let mut cancelled = false;
    root.visit_entries(&mut scratch, &mut |name| {
        if cancel() {
            cancelled = true;
            return Err(io::ErrorKind::Interrupted.into());
        }
        if staging_profile(name).is_some() {
            file_stamp(&root.open_readonly_file(name)?)
                .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
            count = count.checked_add(1).ok_or(io::ErrorKind::InvalidData)?;
        }
        Ok(())
    })
    .map_err(|e| {
        if cancelled {
            StagingIssue::Cancelled
        } else {
            StagingIssue::Io(e.kind())
        }
    })?;
    Ok(count)
}
