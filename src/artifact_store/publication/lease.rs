use super::*;

use crate::storage::maintenance::lifecycle::{
    controls::try_begin_root_publication, ownership::ReferenceMutation,
};
pub(super) fn publish(
    mutation: &ReferenceMutation<'_>,
    root_path: &Path,
    root: &RootedDirectory,
    key: &str,
    partition: &GraphPartition,
) -> Result<ArtifactWriteOutcome, NativeError> {
    let mut capability =
        trace_origin_result!("capability", mutation.artifact_root_producer_capability())
            .unwrap_or(None);
    #[cfg(test)]
    report(mutation, capability.is_none());
    // Tracking is optional. Primary no-replace/equality semantics and actual
    // anchored transport are identical when controls are missing or busy.
    let publication = match capability.as_mut() {
        Some(cap) => trace_origin_result!("publication lease", try_begin_root_publication(cap))
            .unwrap_or(None),
        None => None,
    };
    #[cfg(test)]
    if publication.is_none() {
        eprintln!("artifact origin publication lease unavailable");
    }

    publish::run(root_path, root, key, partition, publication.as_ref())
}
#[cfg(test)]
fn report(mutation: &ReferenceMutation<'_>, unavailable: bool) {
    if unavailable {
        eprintln!(
            "artifact origin capability unavailable: {:?}",
            mutation.pending_reason()
        );
    }
}
