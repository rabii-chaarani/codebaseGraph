mod directory;

use super::PreparedLegacyScope;
use crate::storage::maintenance_legacy_guard::{Binding, Record};

pub(super) fn matches(prepared: &PreparedLegacyScope, binding: &Binding, record: &Record) -> bool {
    let location = &prepared.location;
    let entries = &prepared.captured.entries;
    binding.kind == location.kind
        && binding.key == location.key
        && binding.root == entries[0].stamp.unwrap().identity()
        && directory::matches(prepared, record)
        && record.cache == entries[2].stamp.unwrap().identity()
}
