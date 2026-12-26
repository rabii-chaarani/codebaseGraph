use super::COUNT;
use crate::storage::locks::RootedDirectory;
use {
    crate::storage::maintenance::lifecycle::controls::BINDING_NAME,
    crate::storage::maintenance::lifecycle::controls::DATA_NAMES,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_NAME,
    crate::storage::maintenance::lifecycle::controls::STREAM_NAME,
};

pub(super) const NAMES: [&[u8]; COUNT] = [
    DATA_NAMES[0],
    DATA_NAMES[1],
    SELECTOR_NAME,
    STREAM_NAME,
    BINDING_NAME,
    b".use-cohort.json",
    b".workspace-startup.lock",
    b".workspace-removal.data0",
    b".workspace-removal.data1",
    b".workspace-removal.selector",
    b".workspace-removal.binding",
    b".generation-startup.lock",
    b".generation-startup.data0",
    b".generation-startup.data1",
    b".generation-startup.selector",
    b".generation-startup.binding",
    b".reference-activity.lock",
    b".reference-epoch.lock",
    b"worker.lock",
    b".reference-epoch",
];
pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn destination(
    index: usize,
) -> bool {
    matches!(index, 6 | 11..=15 | 18)
}

pub(super) fn parent<'a>(
    index: usize,
    managed: &'a RootedDirectory,
    artifact: &'a RootedDirectory,
) -> &'a RootedDirectory {
    if destination(index) {
        managed
    } else {
        artifact
    }
}
