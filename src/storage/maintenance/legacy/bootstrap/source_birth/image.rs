use crate::storage::maintenance::legacy::guard::STATE_BYTES;

pub(super) type StateImage = [u8; STATE_BYTES as usize];
