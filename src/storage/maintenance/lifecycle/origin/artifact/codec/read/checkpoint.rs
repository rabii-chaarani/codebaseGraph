use super::super::super::super::wire::field;
use super::super::super::{OriginPhase, FRAME};
use {crate::storage::locks::FileIdentity, crate::storage::locks::FixedFileStamp};

pub(super) fn decode(
    bytes: &[u8; FRAME],
    phase: OriginPhase,
    payload: FileIdentity,
    byte_len: u64,
    payload_sha256: [u8; 32],
) -> Option<Option<FixedFileStamp>> {
    let checkpoint = field(bytes, 296);
    if !phase.has_completion() {
        let empty = byte_len == 0 && payload_sha256 == [0; 32] && checkpoint == [0; 80];
        return empty.then_some(None);
    }
    if bytes[320] != 0 {
        return None;
    }
    let stamp = FixedFileStamp::decode_checkpoint(&checkpoint).ok()?;
    (stamp.identity() == payload && stamp.len() == byte_len).then_some(Some(stamp))
}
