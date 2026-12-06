use crate::storage::maintenance_legacy_guard::STATE_BYTES;

pub(super) type StateImage = [u8; STATE_BYTES as usize];
