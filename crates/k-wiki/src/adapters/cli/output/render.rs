use super::*;
pub(super) fn success(
    stdout: &mut impl Write,
    payload: TransportPayload,
    machine_readable: bool,
) -> Result<i32, String> {
    if machine_readable {
        write_json_line(stdout, &payload.structured)?;
    } else {
        writeln!(stdout, "{}", payload.text).map_err(|error| error.to_string())?;
    }
    Ok(payload.exit_code)
}
pub(super) fn failure(
    stderr: &mut impl Write,
    error: TransportError,
    machine_readable: bool,
) -> Result<i32, String> {
    if machine_readable {
        write_json_line(
            stderr,
            &serde_json::json!({
                "error": {
                    "code": error.code,
                    "message": error.message,
                    "details": error.details,
                    "retryable": error.retryable,
                }
            }),
        )?;
    } else {
        writeln!(stderr, "{}: {}", error.code, error.message)
            .map_err(|write_error| write_error.to_string())?;
    }
    Ok(1)
}

fn write_json_line(writer: &mut impl Write, value: &serde_json::Value) -> Result<(), String> {
    serde_json::to_writer(&mut *writer, value).map_err(|error| error.to_string())?;
    writeln!(writer).map_err(|error| error.to_string())
}
