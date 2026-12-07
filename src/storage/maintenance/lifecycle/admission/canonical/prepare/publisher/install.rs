use super::super::locks::Captured;
use super::state::Publisher;
use crate::storage::maintenance::lifecycle::admission::{Entry, RootOriginBinding};
use std::fs::File;

impl Publisher {
    pub(in super::super) fn install(
        self,
        locks: &mut Captured,
    ) -> (Entry, RootOriginBinding, File) {
        locks.install_selector(self.selector);
        (self.entry, self.scope, self.file)
    }
}
