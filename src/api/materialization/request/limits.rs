use super::*;
pub(super) fn resolve(
    options: &MaterializeOptions,
    config_rules: &ConfigScanRules,
) -> Result<(u64, usize), String> {
    let spill_chunk_mib = options
        .spill_chunk_mib
        .or(config_rules.spill_chunk_mib)
        .unwrap_or(crate::api::context::DEFAULT_SPILL_CHUNK_MIB);
    let max_parallelism = options
        .max_parallelism
        .or(config_rules.max_parallelism)
        .unwrap_or(crate::api::context::DEFAULT_MAX_PARALLELISM);
    validate_execution_options(spill_chunk_mib, max_parallelism)?;
    Ok((spill_chunk_mib, max_parallelism))
}
fn validate_execution_options(spill_chunk_mib: u64, max_parallelism: usize) -> Result<(), String> {
    if spill_chunk_mib == 0 || max_parallelism == 0 {
        return Err("spill_chunk_mib and max_parallelism must be positive".into());
    }
    Ok(())
}
