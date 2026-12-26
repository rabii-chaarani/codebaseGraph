use crate::storage::maintenance::collection::backup::{MemoryBox, RestoreControl};

use super::Handles;

pub(in crate::storage::maintenance::collection::backup) struct PreparedMutation {
    pub(in crate::storage::maintenance::collection::backup) handles: Handles,
    pub(in crate::storage::maintenance::collection::backup) control: MemoryBox<RestoreControl>,
}
