#[cfg(test)]
use std::path::Path;

use crate::error::NativeError;

#[cfg(test)]
use super::super::ArtifactUseLease;
use super::super::{invalid, ReferenceActivity, ReferenceDomain, ReferenceEpoch};
use super::ReferenceMutation;

mod existing;

impl ReferenceMutation<'static> {
    /// Producing paths may create a previously absent artifact root. Acquire
    /// and retain its real use guard BEFORE any data effect, so a concurrent
    /// domain initializer cannot bless an in-flight untracked producer.
    #[cfg(test)]
    pub(crate) fn begin_producing(root: &Path) -> Result<Self, NativeError> {
        let producer = ArtifactUseLease::acquire_shared(root)?;
        Ok(Self {
            _root_use: Some(producer.lock),
            activity: producer
                .reference_activity
                .unwrap_or_else(|| ReferenceActivity::untracked("reference_epoch_missing")),
            borrowed_root_use: None,
        })
    }

    #[cfg(test)]
    pub(crate) fn begin_existing(root: &Path) -> Result<Self, NativeError> {
        existing::begin(root, None, false, None)?
            .ok_or_else(|| invalid("reference_activity_in_use"))
    }
    pub(crate) fn begin_in_domain(domain: &ReferenceDomain) -> Result<Self, NativeError> {
        existing::begin(&domain.artifact_root, Some(domain), false, None)?
            .ok_or_else(|| invalid("reference_activity_in_use"))
    }
    /// Destructive retirement requires all readers, including root-only
    /// artifact users, to leave before invalidating the reference epoch.
    pub(in crate::storage::maintenance::lifecycle) fn try_begin_retirement(
        domain: &ReferenceDomain,
        epoch: &ReferenceEpoch,
    ) -> Result<Option<Self>, NativeError> {
        existing::begin(&domain.artifact_root, Some(domain), true, Some(epoch))
    }
    pub(crate) fn try_begin_in_domain(
        domain: &ReferenceDomain,
    ) -> Result<Option<Self>, NativeError> {
        existing::begin(&domain.artifact_root, Some(domain), true, None)
    }
}

impl ReferenceMutation<'_> {
    #[cfg(test)]
    pub(crate) fn tracked(&self) -> bool {
        self.activity.reason.is_none()
    }
    #[cfg(test)]
    pub(crate) fn pending_reason(&self) -> Option<&str> {
        self.activity.reason.as_deref()
    }
}
