use super::{RootedDirectory, StagingLeafMutation};
use crate::storage::locks::FileIdentity;

impl StagingLeafMutation<'_> {
    pub(crate) fn source_parent(&self) -> &RootedDirectory {
        self.parent
    }
    pub(crate) fn name(&self) -> &[u8] {
        &self.leaf.name[..usize::from(self.leaf.name_len)]
    }
    pub(crate) fn payload_identity(&self) -> FileIdentity {
        self.leaf.stamp.identity()
    }
}
