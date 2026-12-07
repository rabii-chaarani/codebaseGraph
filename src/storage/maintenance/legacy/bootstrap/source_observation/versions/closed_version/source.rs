use super::{phase, FileIdentity, FixedFileStamp, LegacyClosedVersion};

impl LegacyClosedVersion {
    /// Links a retirement phase to the same previously prepared source.
    pub(crate) fn same_job_source(&self, original: &Self) -> bool {
        phase::follows(self, original)
            && controls(self) == controls(original)
            && member(self) == member(original)
    }
}

fn controls(
    version: &LegacyClosedVersion,
) -> (
    FileIdentity,
    FileIdentity,
    FileIdentity,
    &[u8; 32],
    &[u8; 32],
) {
    (
        version.root,
        version.state,
        version.gate,
        &version.nonce,
        &version.job,
    )
}

fn member(
    version: &LegacyClosedVersion,
) -> (
    FileIdentity,
    Option<FixedFileStamp>,
    Option<FixedFileStamp>,
    FileIdentity,
) {
    (
        version.member,
        version.database,
        version.manifest,
        version.cache,
    )
}
