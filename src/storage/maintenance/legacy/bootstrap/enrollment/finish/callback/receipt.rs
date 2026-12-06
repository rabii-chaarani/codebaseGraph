use super::{Boundary, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, FixedControlKind as Kind, FixedFileStamp};

pub(super) fn capture(
    prepared: &mut PreparedLegacyScope,
    boundary: &Boundary,
) -> Result<(), FixedControlError> {
    let custody = &boundary.custody;
    let guards = &boundary.guards;
    for (index, file) in [
        (6, custody.write.writer.file()),
        (7, guards.family.file()),
        (8, guards.native.file()),
        (9, guards.root_use.file()),
    ] {
        prepared.captured.entries[index].stamp = Some(FixedFileStamp::capture(file, Kind::File)?);
    }
    Ok(())
}
