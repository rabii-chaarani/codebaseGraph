mod output;
use crate::args;
use crate::native_target::ensure_native_host;
use crate::native_target::NativeTarget;
use crate::support::unique_temp_dir;
use std::fs;
use std::path::Path;

mod staging;
pub(crate) fn native_artifact(args: Vec<String>) -> Result<(), String> {
    let options = args::parse_options(&args, &["--target", "--commit-sha", "--output"])?;
    let target = NativeTarget::parse(args::required_option(&options, "--target")?)?;
    let commit_sha = args::required_option(&options, "--commit-sha")?;
    args::validate_commit_sha(commit_sha)?;
    let output = Path::new(args::required_option(&options, "--output")?);
    ensure_native_host(target)?;

    let version = output::prepare(output)?;
    let staging = unique_temp_dir(&format!("native_artifact_{}", target.as_str()))?;
    let result = staging::assemble(target, &version, commit_sha, output, &staging);
    let _ = fs::remove_dir_all(&staging);
    result
}
