use super::super::{
    CanonicalMutation, EpochAdvance, PreparedCanonical, RootOriginBinding, RootedDirectory,
};

impl CanonicalMutation<'_> {
    pub(crate) fn directory(&self) -> &RootedDirectory {
        self.directory
    }
    pub(crate) fn origin_scope(&self) -> RootOriginBinding {
        self.origin
    }
    pub(crate) fn epoch(&self) -> EpochAdvance {
        self.advance
    }
}

impl PreparedCanonical {
    /// Advisory origin facts for offslot receipt/journal preparation; this
    /// getter does not transfer any current namespace authority.
    pub(crate) fn origin_scope(&self) -> RootOriginBinding {
        self.origin
    }
}
