use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance_generation_gate::files::generation::open_generation;

pub(in crate::storage::maintenance_generations) enum DirectoryObservation {
    Present(RootedDirectory),
    Missing,
    Replaced,
}

pub(in crate::storage::maintenance_generations) fn observe(
    root: &RootedDirectory,
    generation: (&[u8; 128], u8),
    expected: FileIdentity,
) -> Result<DirectoryObservation, NativeError> {
    match open_generation(root, generation.0, generation.1) {
        Ok(directory) if directory.identity() == expected => {
            Ok(DirectoryObservation::Present(directory))
        }
        Ok(_) => Ok(DirectoryObservation::Replaced),
        Err(NativeError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(DirectoryObservation::Missing)
        }
        Err(error) => Err(error),
    }
}
