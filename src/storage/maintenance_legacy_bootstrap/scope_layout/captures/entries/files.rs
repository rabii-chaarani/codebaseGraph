use crate::storage::locks::{FixedControlError, FixedControlKind as Kind, FixedControlScratch};
use crate::storage::maintenance_legacy_bootstrap::entry::{capture, Entry};
use crate::storage::maintenance_legacy_bootstrap::scope_layout::{
    location::Location, paths::Paths,
};

pub(super) fn entries(
    location: &Location,
    paths: &Paths,
    scratch: &mut FixedControlScratch,
) -> Result<[Entry; 6], FixedControlError> {
    Ok([
        capture(&location.database, Kind::File, true, scratch)?,
        capture(&location.manifest, Kind::File, true, scratch)?,
        capture(&location.writer, Kind::File, true, scratch)?,
        capture(&paths.family, Kind::File, true, scratch)?,
        capture(&paths.native, Kind::File, true, scratch)?,
        capture(&paths.root_use, Kind::File, true, scratch)?,
    ])
}
