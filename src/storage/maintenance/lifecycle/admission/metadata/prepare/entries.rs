mod observe;
mod publisher;
mod slots;

use super::super::super::Entry;
use crate::storage::maintenance::lifecycle::controls::PublisherBinding;
use std::fs::File;

pub(super) struct Captured {
    pub(super) root: Entry,
    pub(super) root_use: Entry,
    pub(super) cohort: Entry,
    pub(super) binding: Entry,
    pub(super) slots: Slots,
    pub(super) publisher: PublisherBinding,
    pub(super) _publisher_file: File,
}

pub(super) struct Slots {
    pub(super) selector: Entry,
    pub(super) data: [Entry; 2],
    pub(super) data_files: [File; 2],
}
