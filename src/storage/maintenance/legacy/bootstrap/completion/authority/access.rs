use super::LegacyCompletionAuthority;
use crate::storage::locks::{FixedLockedFile, RootedDirectory};

impl LegacyCompletionAuthority<'_> {
    pub(crate) fn directory(&self) -> &RootedDirectory {
        &self.custody.root
    }
    pub(crate) fn member_parent(&self) -> &RootedDirectory {
        &self.custody.parent
    }
    pub(crate) fn member_name(&self) -> &[u8] {
        self.custody.member_name
    }
    pub(crate) fn artifact_use_guard(&self) -> Option<&FixedLockedFile> {
        self.custody.artifact_use.as_ref()
    }
}
