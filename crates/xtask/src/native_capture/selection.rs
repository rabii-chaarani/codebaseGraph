use serde_json::Value;
use std::{collections::BTreeSet, fs, path::PathBuf};

pub(crate) fn unique_native_test_cli(candidates: BTreeSet<PathBuf>) -> Result<PathBuf, String> {
    if candidates.len() != 1 {
        return Err(format!(
            "expected one source-bound normal codebase-graph CLI compiler artifact, got {}",
            candidates.len()
        ));
    }
    Ok(candidates
        .into_iter()
        .next()
        .expect("one captured executable"))
}

pub(super) fn executable(message: &Value) -> Result<PathBuf, String> {
    let executable = message["executable"]
        .as_str()
        .ok_or("native-test normal CLI artifact has no executable")?;
    let executable = fs::canonicalize(executable).map_err(|error| error.to_string())?;
    if !executable.is_file() {
        return Err("native-test CLI artifact is not a file".into());
    }
    Ok(executable)
}
