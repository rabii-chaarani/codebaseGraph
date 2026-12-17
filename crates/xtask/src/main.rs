mod args;
mod ci;
mod commands;
mod graph_smoke;
mod macos;
mod native_artifacts;
mod native_capture;
mod native_package;
mod native_target;
mod native_tests;
mod release;
mod release_metadata;
mod repo_checks;
mod support;
mod wiki_smoke;
mod workflows;

#[cfg(test)]
#[path = "macos/tests/installer.rs"]
mod macos_installer_tests;
#[cfg(test)]
#[path = "tests/entrypoint.rs"]
mod tests;

use crate::args::parse_options;
use crate::args::required_option;
use crate::args::validate_commit_sha;
use crate::release_metadata::validate_crate_size;
use crate::support::copy_file;
use crate::support::sha256_file;
use crate::support::unique_temp_dir;
use std::env;

#[cfg(all(test, unix))]
use crate::native_target::NATIVE_TARGETS;
#[cfg(test)]
use crate::release_metadata::cargo_version;

fn main() {
    if let Err(error) = commands::run(env::args().skip(1)) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
