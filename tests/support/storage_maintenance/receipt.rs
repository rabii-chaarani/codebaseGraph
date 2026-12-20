use sha2::{Digest, Sha256};
pub(super) fn published_key(bytes: &[u8]) -> Option<String> {
    if bytes.len() != 2048 {
        return None;
    }
    for (phase, frame) in bytes.as_chunks::<512>().0.iter().enumerate() {
        if &frame[..8] != b"CGORIG01"
            || frame[24] != phase as u8
            || frame[480..] != Sha256::digest(&frame[..480])[..]
        {
            return None;
        }
    }
    let last = &bytes[1536..];
    Some(
        last[64..96]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>(),
    )
}
