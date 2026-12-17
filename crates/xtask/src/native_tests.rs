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
impl CapturedCli {
    fn copy(source: &Path, name: &str) -> Result<Self, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let directory =
            env::temp_dir().join(format!("native-test-cli-{}-{nanos}", std::process::id()));
        fs::create_dir(&directory).map_err(|e| e.to_string())?;
        let captured = Self {
            executable: directory.join(name),
            directory,
        };
        fs::copy(source, &captured.executable).map_err(|e| e.to_string())?;
        if sha256_file(source)? != sha256_file(&captured.executable)? {
            return Err("captured native CLI copy differs from the compiler artifact".into());
        }
        Ok(captured)
    }
}
impl Drop for CapturedCli {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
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

pub(super) fn run(args: Vec<String>) -> Result<(), String> {
    let options = parse_options(&args, &["--target", "--cohort", "--shard"])?;
    let target = NativeTarget::parse(required_option(&options, "--target")?)?;
    let selected = Cohort::parse(options.get("--cohort").map(String::as_str).unwrap_or("all"))?;
    let shard = options
        .get("--shard")
        .map(|s| Shard::parse(s))
        .transpose()?;
    if shard.is_some() && selected == Cohort::All {
        return Err("--shard requires the unit, generation or integration cohort".into());
    }
    ensure_native_host(target)?;
    let suffix = shard
        .map(|s| format!("-{}of{}", s.part, s.total))
        .unwrap_or_default();
    let output = PathBuf::from("diagnostics/tests").join(format!(
        "{}-{}{suffix}",
        target.as_str(),
        selected.name()
    ));
    fs::create_dir_all(&output).map_err(|e| e.to_string())?;
    let metadata = Command::new("cargo")
        .args(["metadata", "--no-deps", "--locked", "--format-version", "1"])
        .output()
        .map_err(|e| e.to_string())?;
    if !metadata.status.success() {
        return Err(String::from_utf8_lossy(&metadata.stderr).into_owned());
    }
    let metadata: Value = serde_json::from_slice(&metadata.stdout).map_err(|e| e.to_string())?;
    let inventory = inventory(&metadata)?;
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
    let commands = if let Some(shard) = shard {
        let mut planned = Vec::new();
        for (index, args) in unsharded.iter().enumerate() {
            // Keep the existing focused preflight once, and all doctests once.
            if args.iter().any(|a| a == "--" || a == "--doc") {
                if shard.part == 1 {
                    planned.push(args.clone());
                }
                continue;
            }
            let listed = list_tests(args, &["--list"], executable)?;
            fs::write(
                output.join(format!("source-{index}-inventory.txt")),
                &listed,
            )
            .map_err(|e| e.to_string())?;
            fs::write(
                output.join(format!("source-{index}-ignored.txt")),
                list_tests(args, &["--list", "--ignored"], executable)?,
            )
            .map_err(|e| e.to_string())?;
            let listing = std::str::from_utf8(&listed).map_err(|e| e.to_string())?;
            let (cases, chunks) = shard.commands(args, listing)?;
            fs::write(
                output.join(format!("source-{index}-selection.json")),
                serde_json::to_vec_pretty(&json!({"part":shard.part,"total":shard.total,
                    "selected_cases":cases,"commands":chunks}))
                .unwrap(),
            )
            .map_err(|e| e.to_string())?;
            planned.extend(chunks);
        }
        planned
    } else {
        unsharded.clone()
    };
    let mut report = json!({"source_sha":env::var("SOURCE_SHA").ok(),"target":target.as_str(),
        "cohort":selected.name(),"cli":executable,"compiler_artifact":compiler_artifact,"cli_sha256":hash,"inventory":inventory,
        "shard":shard.map(|s| json!({"part":s.part,"total":s.total})),"unsharded_commands":unsharded,
        "commands":commands,"executions":[],"capture_seconds":started.elapsed().as_secs_f64()});
    let save = |report: &Value| {
        fs::write(
            output.join("report.json"),
            serde_json::to_vec_pretty(report).unwrap(),
        )
        .map_err(|e| e.to_string())
    };
    save(&report)?;
    let mut failures = Vec::new();
    for (index, args) in commands.iter().enumerate() {
        for (label, extra) in [
            ("inventory", vec!["--list"]),
            ("ignored", vec!["--list", "--ignored"]),
        ] {
            fs::write(
                output.join(format!("{index}-{label}.txt")),
                list_tests(args, &extra, executable)?,
            )
            .map_err(|e| e.to_string())?;
        }
        println!(
            "native test command {}: cargo {}",
            index + 1,
            args.join(" ")
        );
        let now = Instant::now();
        let result = run_command(
            Command::new("cargo")
                .args(args)
                .env("CARGO_BIN_EXE_codebase-graph", executable),
            "native test",
        );
        let seconds = now.elapsed().as_secs_f64();
        println!(
            "native test command {} finished in {seconds:.3}s: {result:?}",
            index + 1
        );
        report["executions"]
            .as_array_mut()
            .unwrap()
            .push(json!({"command":index,"seconds":seconds,"error":result.as_ref().err()}));
        save(&report)?;
        if let Err(error) = result {
            failures.push(error);
            if target == NativeTarget::WindowsX86_64
                && matches!(selected, Cohort::All | Cohort::Unit)
                && index == 0
                && unsharded.first() == Some(args)
            {
                break;
            }
        }
    }
    report["total_seconds"] = json!(started.elapsed().as_secs_f64());
    report["cli_unchanged"] = json!(sha256_file(executable).is_ok_and(|h| h == hash));
    save(&report)?;
    if report["cli_unchanged"] != true {
        return Err("captured native-test CLI changed during execution".into());
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

fn list_tests(args: &[String], extra: &[&str], executable: &Path) -> Result<Vec<u8>, String> {
    let mut command = Command::new("cargo");
    command.args(args);
    if !args.iter().any(|a| a == "--") {
        command.arg("--");
    }
    let listing = command
        .args(extra)
        .env("CARGO_BIN_EXE_codebase-graph", executable)
        .output()
        .map_err(|e| e.to_string())?;
    if !listing.status.success() {
        return Err(format!(
            "native test listing failed: {}",
            String::from_utf8_lossy(&listing.stderr)
        ));
    }
    Ok(listing.stdout)
}

#[cfg(test)]
mod tests;
