mod pins;
mod rooted;

use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) struct Directories {
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) member: RootedDirectory,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) artifact: RootedDirectory,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) root: RootedDirectory,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) pins: pins::Pins,
}

pub(super) fn open(
    prepared: &mut PreparedLegacyScope,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(Directories, MemoryReservation), FixedControlError> {
    let floor =
        crate::storage::maintenance::legacy::budget::owner(&prepared.location.root, memory)?;
    let pins = pins::open(prepared, grant)?;
    let [root, artifact, member] = rooted::open(prepared, &pins)?;
    let directories = Directories {
        member,
        artifact,
        root,
        pins,
    };
    Ok((directories, floor))
}
