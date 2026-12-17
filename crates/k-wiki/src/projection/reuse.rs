use super::*;
pub(super) fn is_full_cache_hit(
    request: &PublishRequest,
    current_manifest: Option<&ProjectionManifest>,
    prepared: &[PreparedBundle],
    diagnostics_hash: &str,
) -> bool {
    let Some(current_manifest) = current_manifest else {
        return false;
    };

    current_manifest.okf_version == request.okf_version
        && current_manifest.source_revision == request.source_revision
        && current_manifest.diagnostics_hash == diagnostics_hash
        && prepared.iter().all(|bundle| {
            current_manifest
                .bundles
                .get(&bundle.bundle_id)
                .map(|existing| existing.content_hash == bundle.content_hash)
                .unwrap_or(false)
        })
}
