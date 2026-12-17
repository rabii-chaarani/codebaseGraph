use super::*;

#[test]
fn selector_keeps_direct_paths() {
    let opts = MaterializeOptions {
        db: Some("db".into()),
        manifest: Some("manifest".into()),
        ..Default::default()
    };
    let selected = opts.selector();
    assert_eq!(selected.db_path, opts.db);
    assert_eq!(selected.manifest_path, opts.manifest);
}

#[cfg(test)]
pub(crate) fn materialization_request(
    options: &MaterializeOptions,
    output_format: OutputFormat,
) -> Result<MaterializationRequest, String> {
    Ok(MaterializationRequest {
        repo: options.selector(),
        native_request_path: options.native_request.clone(),
        source_root: options
            .source_root
            .as_ref()
            .map(|path| path.to_string_lossy().to_string()),
        mode: options.mode.clone(),
        include_fts: options.include_fts,
        use_git: options.use_git,
        git_diff: options.git_diff,
        git_base: options.git_base.clone(),
        include_patterns: options.include_patterns.clone(),
        exclude_patterns: options.exclude_patterns.clone(),
        candidate_paths: options.candidate_paths.clone(),
        parallel: options.parallel,
        spill_chunk_mib: options.spill_chunk_mib,
        max_parallelism: options.max_parallelism,
        progress: options.progress,
        output_format,
    })
}
