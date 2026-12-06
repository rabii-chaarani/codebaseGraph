use super::{Entry, FixedFileStamp, FrameFiles};
use crate::storage::locks::FileIdentity;
use std::path::Path;

impl FrameFiles {
    pub(in super::super) fn path(&self, entry: Entry) -> &Path {
        &self.paths[entry as usize]
    }

    pub(in super::super) fn stamp(&self, entry: Entry) -> Option<FixedFileStamp> {
        self.stamps[entry as usize]
    }

    pub(in super::super) fn identity(&self, entry: Entry) -> Option<FileIdentity> {
        self.stamp(entry).map(|stamp| stamp.identity())
    }
}
