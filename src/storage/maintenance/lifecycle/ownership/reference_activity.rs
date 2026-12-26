use crate::storage::locks::{FileIdentity, LockedFile};

mod begin;
pub(super) mod existing;

#[derive(Debug)]
pub(super) struct ReferenceActivity {
    pub(super) guard: Option<LockedFile>,
    #[cfg(test)]
    pub(super) reason: Option<String>,
    pub(super) producer_binding: Option<ArtifactRootProducerBinding>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ArtifactRootProducerBinding {
    pub(super) root: FileIdentity,
    pub(super) coordination: FileIdentity,
    pub(super) incarnation: [u8; 32],
    pub(super) cohort: FileIdentity,
}

impl ReferenceActivity {
    pub(super) fn untracked(_reason: &str) -> Self {
        Self {
            guard: None,
            #[cfg(test)]
            reason: Some(_reason.into()),
            producer_binding: None,
        }
    }
}
