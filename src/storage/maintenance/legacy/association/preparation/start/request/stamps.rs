use crate::storage::maintenance::legacy::association::{
    fixed, File, FixedControlKind, FixedFileStamp, LegacyIssue,
};

pub(super) struct Stamps {
    pub(super) database: FixedFileStamp,
    pub(super) manifest: FixedFileStamp,
}

pub(super) fn capture(database: &File, manifest: &File) -> Result<Stamps, LegacyIssue> {
    let database = FixedFileStamp::capture(database, FixedControlKind::File).map_err(fixed)?;
    let manifest = FixedFileStamp::capture(manifest, FixedControlKind::File).map_err(fixed)?;
    Ok(Stamps { database, manifest })
}
