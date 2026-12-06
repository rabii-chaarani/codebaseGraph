use super::pins::Pins;
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlScratch, FixedFileStamp,
    RootedDirectory,
};
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use std::fs::File;
use std::path::Path;

pub(super) fn open(
    prepared: &mut PreparedLegacyScope,
    pins: &Pins,
) -> Result<[RootedDirectory; 3], FixedControlError> {
    let location = &prepared.location;
    let scratch = &mut prepared.captured.scratch;
    Ok([
        from_pin(&location.root, &pins.root, scratch)?,
        from_pin(&location.artifact, &pins.artifact, scratch)?,
        from_pin(&location.member, &pins.member, scratch)?,
    ])
}

fn from_pin(
    path: &Path,
    pin: &File,
    scratch: &mut FixedControlScratch,
) -> Result<RootedDirectory, FixedControlError> {
    let identity = FixedFileStamp::capture(pin, Kind::Directory)?.identity();
    RootedDirectory::open_fixed(path, identity, true, scratch)
}
