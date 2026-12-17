use super::*;

pub(super) fn finish(
    mut report: Value,
    output: &Path,
    started: Instant,
    executable: &Path,
    hash: &str,
    failures: Vec<String>,
) -> Result<(), String> {
    report["total_seconds"] = json!(started.elapsed().as_secs_f64());
    report["cli_unchanged"] = json!(sha256_file(executable).is_ok_and(|h| h == hash));
    execution::save(output, &report)?;
    if report["cli_unchanged"] != true {
        return Err("captured native-test CLI changed during execution".into());
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}
pub(super) fn diagnostics(
    target: NativeTarget,
    selected: Cohort,
    shard: Option<Shard>,
) -> Result<PathBuf, String> {
    let suffix = shard
        .map(|s| format!("-{}of{}", s.part, s.total))
        .unwrap_or_default();
    let output = PathBuf::from("diagnostics/tests").join(format!(
        "{}-{}{suffix}",
        target.as_str(),
        selected.name()
    ));
    fs::create_dir_all(&output).map_err(|e| e.to_string())?;
    Ok(output)
}
