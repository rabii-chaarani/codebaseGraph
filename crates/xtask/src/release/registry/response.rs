use serde_json::Value;

pub(in crate::release) fn parse_response(stdout: &[u8], version: &str) -> Result<bool, String> {
    let split = stdout
        .iter()
        .rposition(|byte| *byte == b'\n')
        .ok_or_else(|| "crates.io response omitted its HTTP status".to_string())?;
    let body = &stdout[..split];
    let status = std::str::from_utf8(&stdout[split + 1..])
        .map_err(|_| "crates.io HTTP status is invalid".to_string())?;
    match status {
        "404" => Ok(false),
        "200" => {
            let value: Value = serde_json::from_slice(body)
                .map_err(|error| format!("crates.io response is malformed: {error}"))?;
            if value["version"]["num"].as_str() != Some(version)
                || value["version"]["crate"].as_str() != Some("codebase-graph")
            {
                return Err("crates.io returned a mismatched crate version".to_string());
            }
            Ok(true)
        }
        other => Err(format!("crates.io returned unexpected HTTP status {other}")),
    }
}
