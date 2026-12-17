mod response;
pub(super) use response::parse_response;
use std::{path::Path, process::Command};

pub(super) fn query_registry_version_with(curl: &Path, version: &str) -> Result<bool, String> {
    let output = request(curl, version)?;
    if !output.status.success() {
        return Err(format!(
            "crates.io query failed for {version} with status {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    parse_response(&output.stdout, version)
}

fn request(curl: &Path, version: &str) -> Result<std::process::Output, String> {
    let url = format!("https://crates.io/api/v1/crates/codebase-graph/{version}");
    let user_agent = format!(
        "codebaseGraph-release-workflow ({}/{})",
        std::env::var("GITHUB_SERVER_URL").unwrap_or_else(|_| "https://github.com".to_string()),
        std::env::var("GITHUB_REPOSITORY")
            .unwrap_or_else(|_| "rabii-chaarani/codebaseGraph".to_string())
    );
    Command::new(curl)
        .args([
            "--silent",
            "--show-error",
            "--connect-timeout",
            "10",
            "--max-time",
            "30",
            "--user-agent",
            &user_agent,
            "--output",
            "-",
            "--write-out",
            "\n%{http_code}",
            &url,
        ])
        .output()
        .map_err(|error| format!("could not query crates.io for {version}: {error}"))
}
