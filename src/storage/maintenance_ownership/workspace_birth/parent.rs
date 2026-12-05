use crate::error::NativeError;

use super::super::{ArtifactRootProducerCapability, ReferenceDomain, ReferenceMutation};

pub(super) fn current<'a>(
    mutation: &'a ReferenceMutation<'_>,
    domain: &ReferenceDomain,
) -> Result<Option<ArtifactRootProducerCapability<'a>>, NativeError> {
    let Some(parent) = mutation.artifact_root_producer_capability()? else {
        return Ok(None);
    };
    if !parent.revalidate()? || parent.root() != domain.artifact_root() || !domain.revalidate()? {
        return Ok(None);
    }
    Ok(Some(parent))
}
