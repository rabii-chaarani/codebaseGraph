mod directory;

use super::PreparedLegacyScope;
use {
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(super) fn matches(prepared: &PreparedLegacyScope, binding: &Binding, record: &Record) -> bool {
    let location = &prepared.location;
    let entries = &prepared.captured.entries;
    binding.kind == location.kind
        && binding.key == location.key
        && binding.root == entries[0].stamp.unwrap().identity()
        && directory::matches(prepared, record)
        && record.cache == entries[2].stamp.unwrap().identity()
}
