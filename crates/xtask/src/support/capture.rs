use super::smoke_command;
use std::path::Path;

pub(crate) fn run_capture_in<'a, I>(
    executable: &Path,
    args: I,
    current_dir: &Path,
) -> Result<std::process::Output, String>
where
    I: IntoIterator<Item = &'a str>,
{
    run_capture_in_with_env(executable, args, current_dir, &[])
}

pub(crate) fn run_capture_in_with_env<'a, I>(
    executable: &Path,
    args: I,
    current_dir: &Path,
    env_pairs: &[(&str, &str)],
) -> Result<std::process::Output, String>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut command = smoke_command(executable, current_dir)?;
    command.args(args).current_dir(current_dir);
    for (key, value) in env_pairs {
        command.env(key, value);
    }
    command
        .output()
        .map_err(|error| error.to_string())
        .and_then(|output| checked_output(executable, output))
}

fn checked_output(
    executable: &Path,
    output: std::process::Output,
) -> Result<std::process::Output, String> {
    if output.status.success() {
        Ok(output)
    } else {
        Err(format!(
            "command failed with status {}: {}\nstdout:\n{}\nstderr:\n{}",
            output.status,
            executable.display(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

pub(crate) fn run_checked_in<'a, I>(
    executable: &Path,
    args: I,
    current_dir: &Path,
) -> Result<(), String>
where
    I: IntoIterator<Item = &'a str>,
{
    run_capture_in(executable, args, current_dir).map(|_| ())
}
