pub(super) const MAGIC: &[u8; 8] = b"CGGENE01";
pub(super) const DONE_MAGIC: &[u8; 8] = b"CGGENDON";
pub(crate) fn is_generation_payload(payload: &[u8]) -> bool {
    payload.starts_with(MAGIC) || payload.starts_with(DONE_MAGIC)
}

pub(in crate::storage::maintenance::collection::generation_engine) enum PayloadRole {
    Open,
    Completed,
    Other,
}

pub(in crate::storage::maintenance::collection::generation_engine) fn role(
    payload: &[u8],
) -> PayloadRole {
    if payload.starts_with(DONE_MAGIC) {
        PayloadRole::Completed
    } else if payload.starts_with(MAGIC) {
        PayloadRole::Open
    } else {
        PayloadRole::Other
    }
}
