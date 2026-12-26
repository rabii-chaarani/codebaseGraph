use std::path::Path;

use crate::storage::locks::{FileIdentity, LockedFile};

use super::super::reference_activity::ArtifactRootProducerBinding;

mod capture;
mod validate;

/// Same-root producer provenance, never cleanup/destination authority. Fields
/// cannot be reconstructed from a bool, path, serialized record or root name.
/// Both real guards are borrowed from the live mutation; no ownership escapes.
#[derive(Debug)]
pub(crate) struct ArtifactRootProducerCapability<'a> {
    root: &'a Path,
    pub(in crate::storage::maintenance::lifecycle::ownership) root_use: &'a LockedFile,
    activity: &'a LockedFile,
    binding: ArtifactRootProducerBinding,
    _not_send_sync: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl ArtifactRootProducerCapability<'_> {
    pub(crate) fn root(&self) -> &Path {
        // The path comes from the held use guard's parent directory.
        self.root
    }
    pub(crate) fn root_identity(&self) -> FileIdentity {
        self.binding.root
    }
    pub(crate) fn coordination_identity(&self) -> FileIdentity {
        // Return the identity recorded before the producer touched references.
        self.binding.coordination
    }
    pub(crate) fn incarnation(&self) -> [u8; 32] {
        // The nonce also binds the creation generation when inode IDs recur.
        self.binding.incarnation
    }
    pub(crate) fn cohort_identity(&self) -> FileIdentity {
        // The witness must remain linked to the same cohort pathname.
        self.binding.cohort
    }
}
