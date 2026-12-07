mod payload;
mod receipt;

pub(super) use payload::hash_payload;
pub(in crate::storage::maintenance::collection::candidate::artifact) use receipt::receipt_digest;
