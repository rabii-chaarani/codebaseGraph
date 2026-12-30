use super::*;
pub(super) fn resolve(
    options: &MaterializeOptions,
    paths: &RepoPaths,
) -> Result<(Option<NativeManifest>, ConfigScanRules), String> {
    let manifest_path = options
        .manifest
        .clone()
        .unwrap_or_else(|| paths.manifest_path.clone());
    let previous_manifest =
        if options.plan_only && !crate::api::syntax_v6() && manifest_path.exists() {
            Some(read_manifest(&manifest_path)?)
        } else {
            None
        };
    let config_path = options
        .config
        .clone()
        .unwrap_or_else(|| paths.config_path.clone());
    let mut rules = read_materialization_config_rules(&config_path)?;
    rules
        .include_patterns
        .extend(options.include_patterns.clone());
    rules
        .exclude_patterns
        .extend(options.exclude_patterns.clone());
    Ok((previous_manifest, rules))
}
