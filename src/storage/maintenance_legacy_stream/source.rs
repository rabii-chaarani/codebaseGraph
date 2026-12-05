mod active;
mod comparison;
mod image;

use crate::storage::maintenance_legacy_bootstrap::LegacyClosedVersion;

pub(crate) use active::ActiveSourceSnapshot;

#[derive(Clone, Copy)]
pub(super) enum StreamSource {
    Closed(LegacyClosedVersion),
    Active(ActiveSourceSnapshot),
}
