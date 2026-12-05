use crate::error::NativeError;

use super::super::ReferenceMutation;
use super::ArtifactRootProducerCapability;

impl ReferenceMutation<'_> {
    pub(crate) fn artifact_root_producer_capability(
        &self,
    ) -> Result<Option<ArtifactRootProducerCapability<'_>>, NativeError> {
        let (Some(binding), Some(activity)) =
            (self.activity.producer_binding, self.activity.guard.as_ref())
        else {
            return Ok(None);
        };
        let root_use = self
            ._root_use
            .as_ref()
            .or_else(|| self.borrowed_root_use.map(|lease| &lease.lock));
        let Some(root_use) = root_use else {
            return Ok(None);
        };
        let Some(root) = root_use.path().parent() else {
            return Ok(None);
        };
        let capability = ArtifactRootProducerCapability {
            root,
            root_use,
            activity,
            binding,
            _not_send_sync: std::marker::PhantomData,
        };
        if !capability.revalidate()? {
            return Ok(None);
        }
        Ok(Some(capability))
    }
}
