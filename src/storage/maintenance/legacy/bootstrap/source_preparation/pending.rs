use super::PreparedLegacyScope;
use crate::storage::locks::{created_file_nonce, FixedControlError, RootedDirectory};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::guard::read_creation_capsule,
    crate::storage::maintenance::legacy::guard::SourceCreationCapsule,
};

#[inline(never)]
pub(super) fn boxed(
    prepared: &PreparedLegacyScope,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<SourceCreationCapsule>>, FixedControlError> {
    read(prepared)?
        .map(|capsule| MemoryBox::new(capsule, memory).map_err(FixedControlError::Resource))
        .transpose()
}

fn read(
    prepared: &PreparedLegacyScope,
) -> Result<Option<SourceCreationCapsule>, FixedControlError> {
    let directory = RootedDirectory::open_readonly_root(
        &prepared.location.root,
        prepared.captured.entries[0].stamp.unwrap().identity(),
    )?;
    let name = prepared.paths.controls[1]
        .file_name()
        .unwrap()
        .as_encoded_bytes();
    match directory.open_readonly_file(name) {
        Ok(file) => Ok(read_creation_capsule(&directory, &file)?.filter(|capsule| {
            created_file_nonce(&file).ok().flatten() == Some(capsule.permission.job)
        })),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}
