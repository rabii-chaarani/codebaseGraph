pub(crate) fn validate_mcp_smoke_output(output: &std::process::Output) -> Result<(), String> {
    if !output.status.success() {
        return Err(format!(
            "MCP stdio smoke child exited with status {}\nstdout:\n{}\nstderr:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let stdout = std::str::from_utf8(&output.stdout).map_err(|error| {
        format!(
            "MCP stdio smoke stdout is not valid UTF-8: {error}; stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    })?;
    super::validate(stdout, &output.stderr)
}
