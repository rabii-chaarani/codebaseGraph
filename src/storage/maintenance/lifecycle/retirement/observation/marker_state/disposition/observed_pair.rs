use super::{DirectLayout, NativeError};
use {
    crate::storage::locks::FileIdentity,
    crate::storage::maintenance::lifecycle::retirement::observation::regular_identity,
};

pub(super) fn read(
    layout: &DirectLayout,
) -> Result<(Option<FileIdentity>, Option<FileIdentity>), NativeError> {
    Ok((
        regular_identity(layout.db_path())?,
        regular_identity(layout.manifest_path())?,
    ))
}
