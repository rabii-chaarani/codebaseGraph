use crate::storage::locks::{
    path_identity, read_coordination_incarnation, FixedControlError,
    FixedControlProblem as Problem, RootedDirectory,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::Path;

pub(in crate::storage::maintenance::legacy::bootstrap) fn existing_coordination_nonce(
    path: &Path,
) -> Result<Option<[u8; 32]>, FixedControlError> {
    let parent = path
        .parent()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    let root = RootedDirectory::open_readonly_root(
        parent,
        path_identity(parent).map_err(|_| invalid(Problem::Changed))?,
    )?;
    let file = match root.open_readonly_file(
        path.file_name()
            .ok_or_else(|| invalid(Problem::InvalidRecord))?
            .as_encoded_bytes(),
    ) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    read_coordination_incarnation(&file).map_err(|_| invalid(Problem::InvalidRecord))
}
