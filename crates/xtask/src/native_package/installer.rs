mod rejection;
use super::NativeTarget;
use crate::support::run_command;
pub(crate) use rejection::verify_macos_install_rejects_bad_runtime;
use std::{path::Path, process::Command};

pub(crate) fn dry_run_installer(
    target: NativeTarget,
    extracted: &Path,
    install_bin: &Path,
) -> Result<(), String> {
    let mut command = if target == NativeTarget::WindowsX86_64 {
        let mut command = Command::new("pwsh");
        command
            .arg("-File")
            .arg(extracted.join("install.ps1"))
            .arg("-SourceDir")
            .arg(extracted)
            .arg("-BinDir")
            .arg(install_bin)
            .arg("-DryRun");
        command
    } else {
        let mut command = Command::new("bash");
        command
            .arg(extracted.join("install.sh"))
            .arg("--source-dir")
            .arg(extracted)
            .arg("--bin-dir")
            .arg(install_bin)
            .arg("--dry-run");
        command
    };
    run_command(&mut command, "packaged installer dry-run")
}

pub(crate) fn install_macos_package(
    source: &Path,
    destination: &Path,
    dry_run: bool,
) -> Result<(), String> {
    let mut command = Command::new("/bin/bash");
    command
        .arg(source.join("install.sh"))
        .arg("--source-dir")
        .arg(source)
        .arg("--bin-dir")
        .arg(destination);
    if dry_run {
        command.arg("--dry-run");
    }
    run_command(&mut command, "packaged macOS installer")
}
