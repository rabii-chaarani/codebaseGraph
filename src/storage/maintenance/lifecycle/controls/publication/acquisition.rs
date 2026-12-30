use super::RootPublicationLease;
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::ownership::PublicationRootAuthority;

#[cfg(test)]
use crate::storage::maintenance::lifecycle::ownership::ArtifactRootProducerCapability;
mod admitted;
mod binding;
mod committed;
mod selector;

/// Open an existing committed publication under a producer capability.
/// Incomplete controls leave the caller's untracked publication available.
#[cfg(test)]
pub(crate) fn try_begin_root_publication<'a, 'root>(
    capability: &'a mut ArtifactRootProducerCapability<'root>,
) -> Result<Option<RootPublicationLease<'a, 'root>>, NativeError> {
    try_begin_publication(capability)
}

pub(in crate::storage) fn try_begin_publication<'a, 'root>(
    capability: &'a mut (dyn PublicationRootAuthority + 'root),
) -> Result<Option<RootPublicationLease<'a, 'root>>, NativeError> {
    let Some(bound) = binding::prepare(capability)? else {
        return Ok(None);
    };
    let Some(selector) = selector::try_lock(&bound.directory, bound.image.record.selector)? else {
        return Ok(None);
    };
    if !binding::same_name(&bound)? {
        return Ok(None);
    }
    let Some(commit) = committed::read(&bound.directory, &bound.image.record, &selector)? else {
        return Ok(None);
    };
    admitted::finish(capability, bound, selector, commit)
}
