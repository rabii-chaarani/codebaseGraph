use super::*;
mod platform;
pub(super) use platform::{path, unregister};
fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let result = std::process::Command::new(program)
        .args(args)
        .output()
        .map_err(error)?;
    if !result.status.success() {
        return Err(format!(
            "{program} failed: {}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&result.stdout).trim().to_owned())
}
#[cfg(unix)]
fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or("Missing absolute home directory".into())
}
