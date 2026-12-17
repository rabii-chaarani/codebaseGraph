use super::*;
pub(super) fn validate_phase_protocol(version: u64) -> Result<(), String> {
    if version != PHASE_PROTOCOL_VERSION {
        return Err(format!(
            "unsupported Ladybug phase protocol version {version}; expected {PHASE_PROTOCOL_VERSION}; restart the daemon"
        ));
    }
    Ok(())
}
