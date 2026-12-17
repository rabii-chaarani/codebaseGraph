use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

pub(crate) fn record_native_test_cli_artifact(
    message: &Value,
    manifest: &Path,
    candidates: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    if message["reason"] != "compiler-artifact"
        || message["target"]["name"] != "codebase-graph"
        || message["profile"]["test"] != false
        || !message["target"]["kind"]
            .as_array()
            .is_some_and(|kinds| kinds.iter().any(|kind| kind == "bin"))
    {
        return Ok(());
    }
    let actual_manifest = message["manifest_path"]
        .as_str()
        .ok_or("native-test CLI artifact has no source manifest")?;
    if fs::canonicalize(actual_manifest).map_err(|error| error.to_string())? != manifest {
        return Ok(());
    }
    candidates.insert(super::selection::executable(message)?);
    Ok(())
}
