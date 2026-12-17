use crate::native_target::NativeTarget;
use crate::support::run_command;
use std::env;
use std::path::Path;
use std::process::Command;

fn configure_native_build(command: &mut Command, runtime: Option<&Path>) {
    if let Some(library_dir) = runtime {
        command
            .env("OPENSSL_LIB_DIR", library_dir)
            .env("MACOSX_DEPLOYMENT_TARGET", "13.3");
        let flags = env::var("RUSTFLAGS").unwrap_or_default();
        command.env_remove("CARGO_ENCODED_RUSTFLAGS").env(
            "RUSTFLAGS",
            format!("{flags} -C link-arg=-Wl,-headerpad_max_install_names"),
        );
    }
}

pub(super) fn build_native_binaries(
    target: NativeTarget,
    runtime: Option<&Path>,
) -> Result<(), String> {
    let mut graph = Command::new("cargo");
    configure_native_build(&mut graph, runtime);
    graph.args(["build", "--locked", "--release", "--bin", "codebase-graph"]);
    if target.uses_windows_extensions() {
        graph.args(["--features", "bundled-windows-extensions"]);
    }
    run_command(&mut graph, "codebase-graph release build")?;

    let mut wiki = Command::new("cargo");
    configure_native_build(&mut wiki, runtime);
    wiki.args([
        "build",
        "--locked",
        "--release",
        "-p",
        "k-wiki",
        "--bin",
        "k-wiki",
    ]);
    if target.uses_windows_extensions() {
        wiki.args(["--features", "bundled-windows-extensions"]);
    }
    run_command(&mut wiki, "k-wiki release build")
}
