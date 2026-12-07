use super::{FixedLockedFile, Payload, PreparedLegacyScope};
use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlKind as Kind, FixedFileStamp,
};
use crate::storage::maintenance::legacy::guard::Record;

pub(super) fn capture(
    prepared: &PreparedLegacyScope,
    (artifact, member): (FileIdentity, FileIdentity),
    root_use: &FixedLockedFile,
    record: &mut Record,
    payload: Payload,
) -> Result<(), FixedControlError> {
    record.member = member;
    record.member_name = prepared.location.member_name;
    record.member_len = prepared.location.member_len;
    record.cache = artifact;
    record.database = payload.database;
    record.manifest = payload.manifest;
    record.root_use = FixedFileStamp::capture(root_use.file(), Kind::File)?.identity();
    record.job = prepared.captured.job;
    Ok(())
}
