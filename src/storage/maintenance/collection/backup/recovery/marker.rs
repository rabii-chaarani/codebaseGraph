mod creator;
mod directory;
mod intent;

pub(in crate::storage::maintenance::collection::backup) use creator::creator;
pub(in crate::storage::maintenance::collection::backup) use directory::only_origin;
pub(in crate::storage::maintenance::collection::backup) use intent::marker_wire;

pub(in crate::storage::maintenance::collection::backup) const MARKER: &[u8] = b".restore-origin";
