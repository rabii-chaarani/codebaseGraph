use crate::native_target::NativeTarget;
use crate::support::run_command;
use std::process::Command;

fn cargo_build(target: NativeTarget) -> Command {
    let mut command = Command::new("cargo");
    command.args(["build", "--locked", "--release"]);
    if target == NativeTarget::MacosArm64 {
        command.env("MACOSX_DEPLOYMENT_TARGET", "13.3");
    }
    command
}

pub(super) fn build_native_binaries(target: NativeTarget) -> Result<(), String> {
    run_command(
        cargo_build(target).args(["--bin", "codebase-graph"]),
        "codebase-graph release build",
    )?;
    run_command(
        cargo_build(target).args(["-p", "k-wiki", "--bin", "k-wiki"]),
        "k-wiki release build",
    )
}
