use super::*;
pub(super) fn resolve(
    options: &MaterializeOptions,
    paths: &RepoPaths,
) -> Result<ConfigScanRules, String> {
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
    Ok(rules)
}
