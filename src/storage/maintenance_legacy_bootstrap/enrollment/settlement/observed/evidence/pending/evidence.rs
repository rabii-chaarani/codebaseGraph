use super::{FileIdentity, PreparedLegacyScope, Record};

pub(super) fn matches(
    prepared: &PreparedLegacyScope,
    (artifact, member): (FileIdentity, FileIdentity),
    record: &Record,
) -> bool {
    let entries = &prepared.captured.entries;
    record.database == entries[4].stamp
        && record.manifest == entries[5].stamp
        && record.cache == artifact
        && record.member == member
        && record.pending_source_stamp == entries[2].stamp
}
