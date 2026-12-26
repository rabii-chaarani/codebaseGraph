use std::io::Write;
pub(super) fn write_api_response<W: Write>(
    stdout: &mut W,
    payload: &serde_json::Value,
    is_json: bool,
    pretty: bool,
) -> Result<(), String> {
    if is_json {
        let text = if pretty {
            serde_json::to_string_pretty(payload).map_err(|error| error.to_string())?
        } else {
            serde_json::to_string(payload).map_err(|error| error.to_string())?
        };
        writeln!(stdout, "{text}").map_err(|error| error.to_string())
    } else {
        let text = payload
            .get("text")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "block response did not contain text".to_string())?;
        write!(stdout, "{text}").map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn output_preserves_block_bytes_and_terminates_json() {
        let mut bytes = Vec::new();
        let payload = json!({"text":"hello"});
        write_api_response(&mut bytes, &payload, false, false).unwrap();
        assert_eq!(bytes, b"hello");
        bytes.clear();
        write_api_response(&mut bytes, &payload, true, true).unwrap();
        assert_eq!(
            bytes,
            format!("{}\n", serde_json::to_string_pretty(&payload).unwrap()).as_bytes()
        );
        bytes.clear();
        assert_eq!(
            write_api_response(&mut bytes, &json!({}), false, false).unwrap_err(),
            "block response did not contain text"
        );
        assert!(bytes.is_empty());
    }
}
