use super::output;
use std::{path::Path, process::Command};
pub(super) mod dependencies;
mod minimum;
mod rpaths;
mod version;

pub(super) use minimum::parse_macos_minimum;
pub(super) use rpaths::parse_rpaths;
pub(super) use version::parse_version;

pub(super) fn read_dependencies(path: &Path, has_dylib_id: bool) -> Result<Vec<String>, String> {
    let dylib_id = if has_dylib_id {
        Some(read_dylib_id(path)?)
    } else {
        None
    };
    let text = output(
        Command::new("otool").arg("-L").arg(path),
        "inspect Mach-O dependencies",
    )?;
    dependencies::parse_dependencies(&text, dylib_id.as_deref())
}

pub(super) fn read_dylib_id(path: &Path) -> Result<String, String> {
    let text = output(
        Command::new("otool").arg("-D").arg(path),
        "inspect dylib ID",
    )?;
    let ids: Vec<&str> = text
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if ids.len() != 1 {
        return Err(format!(
            "{} must have exactly one dylib ID, got {ids:?}",
            path.display()
        ));
    }
    Ok(ids[0].to_string())
}

pub(super) fn read_rpaths(path: &Path) -> Result<Vec<String>, String> {
    let text = output(
        Command::new("otool").arg("-l").arg(path),
        "inspect Mach-O rpaths",
    )?;
    parse_rpaths(&text)
}
