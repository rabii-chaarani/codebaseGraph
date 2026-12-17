use crate::args::parse_options;
use crate::args::required_option;
use crate::native_capture::capture_native_test_cli;
use crate::native_target::ensure_native_host;
use crate::native_target::NativeTarget;
use crate::support::run_command;
use crate::support::sha256_file;
#[cfg(test)]
use crate::support::unique_temp_dir;
use serde_json::json;
use serde_json::Value;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

mod shards;
use shards::Shard;

struct CapturedCli {
    directory: PathBuf,
    executable: PathBuf,
}
mod cohort;
mod commands;
mod inventory;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cohort {
    All,
    Unit,
    Generation,
    Integration,
}
use commands::commands;
use inventory::inventory;

mod capture;
mod execution;
mod listing;
mod metadata;
mod options;
mod plan;
mod report;
pub(super) fn run(args: Vec<String>) -> Result<(), String> {
    let (target, selected, shard) = options::parse(&args)?;
    let output = report::diagnostics(target, selected, shard)?;
    let inventory = metadata::load()?;
    let unsharded = commands(target, selected, &inventory);
    let started = Instant::now();
    let compiler_artifact = capture_native_test_cli(target)?;
    let captured = CapturedCli::copy(&compiler_artifact, target.binary_names().0)?;
    let executable = captured.executable.as_path();
    let hash = sha256_file(executable)?;
    println!(
        "native-test CLI compiler artifact: {} sha256={hash}",
        executable.display()
    );
    let commands = plan::build(shard, &unsharded, executable, &output)?;
    let mut report = json!({"source_sha":env::var("SOURCE_SHA").ok(),"target":target.as_str(),
        "cohort":selected.name(),"cli":executable,"compiler_artifact":compiler_artifact,"cli_sha256":hash,"inventory":inventory,
        "shard":shard.map(|s| json!({"part":s.part,"total":s.total})),"unsharded_commands":unsharded,
        "commands":commands,"executions":[],"capture_seconds":started.elapsed().as_secs_f64()});
    execution::save(&output, &report)?;
    let preflight = unsharded
        .first()
        .filter(|_| selected.requires_preflight(target));
    let failures = execution::execute(&commands, preflight, executable, &output, &mut report)?;
    report::finish(report, &output, started, executable, &hash, failures)
}
#[cfg(test)]
mod tests;
