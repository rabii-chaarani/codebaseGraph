use super::*;
pub(super) fn control(d: &BuildDescriptorV2, command: &str) -> Result<(), String> {
    let mut stream = endpoint::connect(&d.endpoint)?;
    let payload = payload(&d.nonce, command)?;
    stream.write_all(&payload).map_err(err)?;
    let response_deadline = if command == "START" {
        Instant::now() + DEADLINE
    } else {
        Instant::now() + Duration::from_millis(250)
    };
    if read_socket_frame(&mut stream, response_deadline)? == b"OK" {
        Ok(())
    } else {
        Err("guardian rejected control capability or command".into())
    }
}

pub(super) fn payload(nonce: &str, command: &str) -> Result<Vec<u8>, String> {
    let mut payload = serde_json::to_vec(&Control {
        nonce: nonce.to_owned(),
        command: command.into(),
    })
    .map_err(err)?;
    if payload.len() >= MAX_FRAME {
        return Err("guardian control request too large".into());
    }
    payload.push(b'\n');
    Ok(payload)
}
