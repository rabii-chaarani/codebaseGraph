use crate::storage::maintenance::lifecycle::admission::{Entry, RootOriginBinding};
use std::fs::File;

pub(in super::super) struct Publisher {
    pub(super) entry: Entry,
    pub(super) selector: Entry,
    pub(super) scope: RootOriginBinding,
    pub(super) file: File,
}
