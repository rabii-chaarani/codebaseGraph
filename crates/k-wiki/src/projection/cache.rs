use super::*;
pub(super) fn cache_status(
    prepared: &[PreparedBundle],
    current_manifest: Option<&ProjectionManifest>,
) -> CacheStatus {
    let Some(current_manifest) = current_manifest else {
        return CacheStatus::Miss;
    };

    let reused = prepared
        .iter()
        .filter(|bundle| {
            current_manifest
                .bundles
                .get(&bundle.bundle_id)
                .map(|existing| existing.content_hash == bundle.content_hash)
                .unwrap_or(false)
        })
        .count();

    match reused {
        0 => CacheStatus::Miss,
        value if value == prepared.len() => CacheStatus::Hit,
        _ => CacheStatus::Mixed,
    }
}
