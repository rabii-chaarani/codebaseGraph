use super::*;
pub fn negotiate_protocol_version(requested: &str) -> &'static str {
    match requested {
        "2025-11-25" => "2025-11-25",
        "2025-06-18" => "2025-06-18",
        "2025-03-26" => "2025-03-26",
        "2024-11-05" => "2024-11-05",
        _ => PROTOCOL_VERSION,
    }
}

pub(super) fn initialize(message: &Value, session: &mut McpSession) -> Value {
    let requested = message
        .get("params")
        .and_then(|params| params.get("protocolVersion"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let version = negotiate_protocol_version(requested);
    session.protocol_version = Some(version.to_string());
    json!({
        "protocolVersion": version,
        "capabilities": {
            "tools": {
                "listChanged": false
            }
        },
        "serverInfo": {
            "name": SERVER_NAME,
            "version": env!("CARGO_PKG_VERSION")
        }
    })
}
