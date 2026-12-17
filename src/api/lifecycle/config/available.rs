pub(in crate::api::lifecycle) fn select_available_daemon_port(
    first: u16,
    requested: Option<u16>,
    mut probe: impl FnMut(u16) -> Result<(), String>,
) -> Result<u16, String> {
    if let Some(candidate) = requested {
        return probe(candidate).map(|()| candidate).map_err(|error| {
            format!("requested MCP daemon port {candidate} is unavailable: {error}")
        });
    }
    for offset in 0..128_u16 {
        let candidate = 41_000 + ((first - 41_000 + offset) % 8_000);
        if probe(candidate).is_ok() {
            return Ok(candidate);
        }
    }
    Err("no loopback port is available for the managed MCP daemon".to_string())
}
