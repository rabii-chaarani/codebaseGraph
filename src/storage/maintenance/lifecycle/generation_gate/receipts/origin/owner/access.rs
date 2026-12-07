use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

use super::OriginOwner;

impl OriginOwner {
    pub(crate) fn scope(self) -> RootOriginBinding {
        self.scope
    }

    pub(crate) fn writer(self) -> FileIdentity {
        self.writer
    }
}
