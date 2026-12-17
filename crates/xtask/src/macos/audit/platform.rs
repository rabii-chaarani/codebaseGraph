use crate::macos::{
    load_commands::{parse_macos_minimum, parse_rpaths},
    output,
};
use std::{path::Path, process::Command};

pub(super) fn architecture(path: &Path) -> Result<(), String> {
    let archs = output(
        Command::new("lipo").arg("-archs").arg(path),
        "inspect Mach-O architecture",
    )?;
    let archs: Vec<&str> = archs.split_whitespace().collect();
    if archs != ["arm64"] {
        return Err(format!(
            "{} must contain only arm64, found {archs:?}",
            path.display()
        ));
    }
    Ok(())
}
pub(super) fn commands(path: &Path) -> Result<(), String> {
    let load_commands = output(
        Command::new("otool").arg("-l").arg(path),
        "inspect Mach-O load commands",
    )?;
    let minimum = parse_macos_minimum(&load_commands)?;
    if minimum > (13, 3, 0) {
        return Err(format!(
            "{} has macOS minimum {}.{}.{} above 13.3",
            path.display(),
            minimum.0,
            minimum.1,
            minimum.2
        ));
    }
    let rpaths = parse_rpaths(&load_commands)?;
    if !rpaths.is_empty() {
        return Err(format!(
            "{} retains LC_RPATH entries: {rpaths:?}",
            path.display()
        ));
    }
    Ok(())
}
