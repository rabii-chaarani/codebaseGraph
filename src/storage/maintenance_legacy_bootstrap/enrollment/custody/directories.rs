mod pins;
mod reserve;
mod rooted;

use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryReservation, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::PreparedLegacyScope;

pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) struct Directories {
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) member: RootedDirectory,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) artifact: RootedDirectory,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) root: RootedDirectory,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) pins: pins::Pins,
}

pub(super) fn open(
    prepared: &mut PreparedLegacyScope,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(Directories, MemoryReservation), FixedControlError> {
    let floor = reserve::owner(&prepared.location.root, memory)?;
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
