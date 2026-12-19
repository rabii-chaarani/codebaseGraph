use super::*;

pub(super) fn compare(
    options: &MaterializeOptions,
    manifest: &Path,
    cancelled: &impl Fn() -> bool,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    let mut request = build_request(options)?;
    request.previous_manifest = Some(read_manifest(manifest)?);
    let mut diff = crate::scan::refresh_diff(&request, cancelled).map_err(|e| e.to_string())?;
    diff.unchanged.clear();
    Ok(NativeSyntaxMaterializationResponse {
        diff,
        skipped: true,
        storage_format: "managed_v2".into(),
        ..Default::default()
    })
}
