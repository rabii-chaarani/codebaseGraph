use sha2::Digest;
use sha2::Sha256;
use std::env;
use std::fs;
use std::fs::File;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

pub(crate) fn copy_file(
    source: impl AsRef<Path>,
    destination: impl AsRef<Path>,
) -> Result<(), String> {
    let source = source.as_ref();
    let destination = destination.as_ref();
    fs::copy(source, destination).map_err(|error| {
        format!(
            "failed to copy {} to {}: {error}",
            source.display(),
            destination.display()
        )
    })?;
    Ok(())
}

pub(crate) fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file =
        File::open(path).map_err(|error| format!("failed to open {}: {error}", path.display()))?;
    let mut digest = Sha256::new();
    std::io::copy(&mut file, &mut digest).map_err(|error| error.to_string())?;
    Ok(format!("{:x}", digest.finalize()))
}

pub(crate) fn all_files_under(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(all_files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}

pub(crate) fn run_command(command: &mut Command, description: &str) -> Result<(), String> {
    let status = command
        .status()
        .map_err(|error| format!("failed to run {description}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{description} failed with status {status}"))
    }
}

pub(crate) fn smoke_command(executable: &Path, fixture: &Path) -> Result<Command, String> {
    let mut command = Command::new(executable);
    if cfg!(target_os = "macos") {
        let home = fixture.join("smoke-home");
        fs::create_dir_all(&home).map_err(|error| error.to_string())?;
        for (key, _) in env::vars_os() {
            let name = key.to_string_lossy();
            if name.starts_with("DYLD_") || name.starts_with("OPENSSL_") {
                command.env_remove(key);
            }
        }
        command
            .env("HOME", home)
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin");
    }
    Ok(command)
}

pub(crate) fn run_capture_in<'a, I>(
    executable: &Path,
    args: I,
    current_dir: &Path,
) -> Result<std::process::Output, String>
where
    I: IntoIterator<Item = &'a str>,
{
    smoke_command(executable, current_dir)?
        .args(args)
        .current_dir(current_dir)
        .output()
        .map_err(|error| error.to_string())
        .and_then(|output| {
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
        })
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
        .and_then(|output| {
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
        })
}

pub(crate) fn run_checked_in<'a, I>(
    executable: &Path,
    args: I,
    current_dir: &Path,
) -> Result<(), String>
where
    I: IntoIterator<Item = &'a str>,
{
    let output = smoke_command(executable, current_dir)?
        .args(args)
        .current_dir(current_dir)
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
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

pub(crate) fn unique_temp_dir(prefix: &str) -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let path = env::temp_dir().join(format!("{prefix}_{nanos}"));
    fs::create_dir_all(&path).map_err(|error| error.to_string())?;
    Ok(path)
}

pub(crate) fn files_under(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|item| item.to_str())
            .unwrap_or_default();
        if name == ".git" || name == "target" || name == ".codebaseGraph" || name == ".kwiki" {
            continue;
        }
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}
