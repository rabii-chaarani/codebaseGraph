use crate::storage::maintenance::collection::backup::RootedDirectory;

use std::io;

pub(in crate::storage::maintenance::collection::backup) fn only_origin(
    directory: &RootedDirectory,
    scratch: &mut [u8; 4096],
) -> std::io::Result<bool> {
    let mut known = true;
    match directory.visit_entries(scratch, &mut |name| {
        if name == crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME {
            Ok(())
        } else {
            known = false;
            Err(io::ErrorKind::Interrupted.into())
        }
    }) {
        Ok(()) => Ok(true),
        Err(error) if !known && error.kind() == io::ErrorKind::Interrupted => Ok(false),
        Err(error) => Err(error),
    }
}
