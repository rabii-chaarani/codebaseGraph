pub(in crate::storage::maintenance::collection::candidate::terminal::output) struct Source {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) name: [u8; 255],
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) length: u8,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) receipt_only: bool,
    pub(in crate::storage::maintenance::collection::candidate::terminal::output) root_metadata_receipt:
        bool,
}

mod control;
mod select;
