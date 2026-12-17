mod archive;
use archive::extract_verified_source;
use std::path::Path;
use std::process::Command;

const OPENSSL_VERSION: &str = "3.6.2";
const OPENSSL_SHA256: &str = "aaf51a1fe064384f811daeaeb4ec4dce7340ec8bd893027eee676af31e83a04f";
const OPENSSL_SOURCE_URL: &str =
    "https://github.com/openssl/openssl/releases/download/openssl-3.6.2/openssl-3.6.2.tar.gz";
const DEPLOYMENT_TARGET: &str = "13.3";
const SOURCE_TOP: &str = "openssl-3.6.2";
const SSL_SOURCE_NAME: &str = "libssl.3.dylib";
const CRYPTO_SOURCE_NAME: &str = "libcrypto.3.dylib";

pub const PAYLOAD_FILES: [&str; 3] = [
    "libcodebasegraph-ssl-3.6.2.dylib",
    "libcodebasegraph-crypto-3.6.2.dylib",
    "openssl-3.6.2-LICENSE.txt",
];

mod load_commands;
mod source;
pub use source::prepare_openssl;

mod audit;
mod dependencies;
mod package;
mod runtime;
#[cfg(test)]
use load_commands::{parse_macos_minimum, parse_rpaths};
pub use package::validate_package;
pub use runtime::stage_runtime;

fn is_apple_system_library(path: &str) -> bool {
    path.starts_with("/System/Library/") || path.starts_with("/usr/lib/")
}

fn verify_signature(path: &Path) -> Result<(), String> {
    let mut command = Command::new("codesign");
    command.args(["--verify", "--strict"]).arg(path);
    run(
        &mut command,
        &format!("strict code-signature verification for {}", path.display()),
    )
}

fn output(command: &mut Command, description: &str) -> Result<String, String> {
    let result = command
        .output()
        .map_err(|error| format!("failed to run {description}: {error}"))?;
    if !result.status.success() {
        return Err(format!(
            "{description} failed with status {}: {}",
            result.status,
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    String::from_utf8(result.stdout)
        .map_err(|error| format!("{description} returned non-UTF-8 output: {error}"))
}

fn run(command: &mut Command, description: &str) -> Result<(), String> {
    let status = command
        .status()
        .map_err(|error| format!("failed to run {description}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{description} failed with status {status}"))
    }
}

#[cfg(test)]
mod tests;
