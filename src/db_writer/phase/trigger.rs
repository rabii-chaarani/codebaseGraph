use super::*;

pub(super) fn read(directory: &Path, pid: u32) -> Result<Option<String>, String> {
    let mut trigger = None;
    // A fixture can target the PID from its ready handshake without faulting
    // a replacement loader that starts before the trigger is removed.
    for path in [
        directory.join(format!("ALLOCATE_BYTES-{pid}")),
        directory.join("ALLOCATE_BYTES"),
    ] {
        match fs::read_to_string(path) {
            Ok(text) => {
                trigger = Some(text);
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("failed to read test phase memory trigger: {error}")),
        }
    }
    Ok(trigger)
}
