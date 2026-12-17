use super::*;
pub(super) fn manifest_entries(pages: &[RenderedPage]) -> Vec<ManifestEntry> {
    let mut manifest_entries = Vec::new();
    for page in pages {
        manifest_entries.push(ManifestEntry {
            kind: page.kind,
            route: page.route.clone(),
            output_path: page.output_path.to_string_lossy().into_owned(),
            title: page.title.clone(),
        });
    }
    manifest_entries
}
pub(super) fn manifest_asset(
    manifest: &RouteManifest,
    manifest_route: RouteTarget,
) -> Result<RenderedAsset, RenderError> {
    let manifest_bytes = serde_json::to_vec_pretty(manifest).map_err(RenderError::serde)?;
    Ok(RenderedAsset {
        route: manifest_route.route,
        output_path: manifest_route.output_path,
        content_type: "application/json".to_owned(),
        bytes: manifest_bytes,
    })
}
