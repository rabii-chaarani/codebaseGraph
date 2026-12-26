use super::artifact::record_native_test_cli_artifact;
use serde_json::Value;
use std::{
    collections::BTreeSet,
    io::BufRead,
    path::{Path, PathBuf},
};

pub(super) fn collect(input: impl BufRead, manifest: &Path) -> Result<BTreeSet<PathBuf>, String> {
    let mut candidates = BTreeSet::new();
    let mut failure = None;
    for line in input.lines() {
        let line = line.map_err(|error| error.to_string())?;
        if let Err(error) = record(&line, manifest, &mut candidates) {
            failure.get_or_insert(error);
        }
    }
    failure.map_or(Ok(candidates), Err)
}

fn record(line: &str, manifest: &Path, candidates: &mut BTreeSet<PathBuf>) -> Result<(), String> {
    let message: Value = serde_json::from_str(line)
        .map_err(|error| format!("invalid native-test compiler message: {error}"))?;
    if let Some(rendered) = message["message"]["rendered"].as_str() {
        eprint!("{rendered}");
    }
    record_native_test_cli_artifact(&message, manifest, candidates)
}
