use crate::storage::locks::FixedFileStamp;

pub(in crate::storage::maintenance::collection::candidate::terminal::output) struct ReceiptState {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) name: [u8; 64],
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) stamp:
        FixedFileStamp,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) nonce: [u8; 32],
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) length: u64,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) append_offset: u64,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) prefix_length:
        usize,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) prefix_digest:
        [u8; 32],
}
