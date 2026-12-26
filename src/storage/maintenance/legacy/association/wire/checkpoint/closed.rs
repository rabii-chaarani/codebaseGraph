use crate::storage::maintenance::legacy::association::{
    FileIdentity, FixedFileStamp, LegacyCheckpoint,
};

impl LegacyCheckpoint {
    pub(crate) fn matches_closed_source(
        &self,
        database: Option<FixedFileStamp>,
        manifest: Option<FixedFileStamp>,
        cache: FileIdentity,
    ) -> bool {
        database == Some(self.database)
            && manifest == Some(self.manifest)
            && cache == self.cache_root
    }
}
