use crate::storage::locks::FileIdentity;

use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

#[cfg(test)]
mod access;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct OriginOwner {
    pub(super) managed: FileIdentity,
    pub(super) scope: RootOriginBinding,
    pub(super) writer: FileIdentity,
}

impl OriginOwner {
    pub(in crate::storage::maintenance::lifecycle::generation_gate) fn matches(
        self,
        managed: FileIdentity,
        scope: RootOriginBinding,
        writer: FileIdentity,
    ) -> bool {
        self == Self {
            managed,
            scope,
            writer,
        }
    }
}
