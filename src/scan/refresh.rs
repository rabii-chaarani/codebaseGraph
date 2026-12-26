use super::*;

/// Compare the entire manifest without spooling files or staging a build.
pub(crate) fn refresh_diff(
    request: &NativeSyntaxMaterializationRequest,
    cancelled: &impl Fn() -> bool,
) -> Result<ManifestDiff, NativeError> {
    request.validate_execution_options()?;
    validate_profile_grammar_versions(&request.profiles)?;
    let files = discovery::collect(
        request,
        &ProfileSet::new(&request.profiles),
        Some(cancelled),
    )?;
    Ok(compute_diff(
        request,
        &files.supported,
        requires_full_source_rebuild(request),
    ))
}
