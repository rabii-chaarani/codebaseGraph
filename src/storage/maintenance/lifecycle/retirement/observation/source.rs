mod binding;
mod files;

use super::{DirectDisposition, DirectLayout};
use {
    crate::storage::maintenance::legacy::guard as legacy,
    crate::storage::maintenance::lifecycle::retirement::marker::root_anchor,
};

pub(super) fn observe(layout: &DirectLayout) -> Option<DirectDisposition> {
    if !binding::default_paths(layout) {
        return None;
    }
    let root = root_anchor(layout, false).ok()?;
    let gate = root.open_readonly_file(legacy::GATE).ok()?;
    let state = root.open_readonly_file(legacy::STATE).ok()?;
    let observed = legacy::observe_files(&root, &gate, &state).ok()?;
    if !binding::matches(layout, &observed.binding) || !files::matches(&root, layout, &observed) {
        return None;
    }
    match observed.record.phase {
        legacy::LegacyPhase::Retiring => Some(DirectDisposition::Retiring),
        legacy::LegacyPhase::Removed => Some(DirectDisposition::Retired),
        _ => None,
    }
}
