use super::{terminal_invalid, FixedControlError, RootedDirectory};

pub(in super::super) fn verify(
    directory: &RootedDirectory,
    name: &[u8],
) -> Result<(), FixedControlError> {
    match directory.open_directory_readonly(name) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
        Ok(_) => Err(terminal_invalid()),
    }
}
