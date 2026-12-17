use super::*;
pub(super) fn build_partition_for_path_with_workers(
    scan: &scan::SourceScan,
    path: &str,
    artifact_store: &ArtifactStore,
) -> Result<PartitionBuildResult, NativeError> {
    let Some(snapshot) = scan.supported.get(path) else {
        return Err(NativeError::InvalidInput(format!(
            "missing scanned source for artifact rebuild: {path}"
        )));
    };

    let profile = profile(scan, path, snapshot)?;
    // A manifest schema upgrade requires one bounded rebuild so the artifact is
    // regenerated under the new schema. Other full-rebuild causes (for example
    // a compatibility-digest change or an explicit full build) may still reuse
    // a byte-compatible raw artifact.
    let previous_entry = scan
        .input
        .previous_manifest
        .as_ref()
        .filter(|manifest| manifest.schema_version == scan.input.manifest_schema_version)
        .and_then(|manifest| manifest.files.get(path));
    super::build::partition(
        &scan.input,
        snapshot,
        profile,
        previous_entry,
        artifact_store,
    )
}

fn profile<'a>(
    scan: &'a scan::SourceScan,
    path: &str,
    snapshot: &SourceSnapshot,
) -> Result<&'a LanguageProfile, NativeError> {
    let Some(language) = snapshot.language.as_deref() else {
        return Err(NativeError::InvalidInput(format!(
            "missing language for artifact rebuild: {path}"
        )));
    };
    find_profile(&scan.profiles, language, path)
}
pub(super) fn find_profile<'a>(
    profiles: &'a [LanguageProfile],
    language: &str,
    path: &str,
) -> Result<&'a LanguageProfile, NativeError> {
    let Some(profile) = profiles.iter().find(|profile| profile.language == language) else {
        return Err(NativeError::InvalidInput(format!(
            "missing language profile for artifact rebuild: {path}"
        )));
    };
    Ok(profile)
}
