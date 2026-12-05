use crate::storage::locks::FileIdentity;

use super::scope::GenerationOriginScope;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct OriginOwner {
    pub(super) managed: FileIdentity,
    pub(super) scope: GenerationOriginScope,
    pub(super) writer: FileIdentity,
}

impl OriginOwner {
    pub(in crate::storage::maintenance_generation_gate) fn matches(
        self,
        managed: FileIdentity,
        scope: GenerationOriginScope,
        writer: FileIdentity,
    ) -> bool {
        self == Self {
            managed,
            scope,
            writer,
        }
    }
}
