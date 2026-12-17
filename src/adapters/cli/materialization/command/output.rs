use std::io::Write;
pub(super) fn write(
    stdout: &mut impl Write,
    payload: &serde_json::Value,
    json: bool,
) -> Result<(), String> {
    if json {
        writeln!(
            stdout,
            "{}",
            serde_json::to_string_pretty(payload).map_err(|error| error.to_string())?
        )
        .map_err(|error| error.to_string())
    } else {
        let text = payload
            .get("text")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "block response did not contain text".to_string())?;
        write!(stdout, "{text}").map_err(|error| error.to_string())
    }
}
