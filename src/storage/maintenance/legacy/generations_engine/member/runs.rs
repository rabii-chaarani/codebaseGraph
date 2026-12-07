use crate::storage::locks::{FixedControlError, RootedDirectory};
pub(in crate::storage::maintenance::legacy::generations_engine) fn managed_runs_empty(
    root: &RootedDirectory,
) -> Result<bool, FixedControlError> {
    let runs = match root.open_directory_readonly(b"runs") {
        Ok(runs) => runs,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.into()),
    };
    let mut empty = true;
    let mut scratch = [0; 4096];
    match runs.visit_entries(&mut scratch, &mut |_| {
        empty = false;
        Err(std::io::ErrorKind::WouldBlock.into())
    }) {
        Ok(()) => Ok(empty),
        Err(error) if !empty && error.kind() == std::io::ErrorKind::WouldBlock => Ok(false),
        Err(error) => Err(error.into()),
    }
}
