mod active;
mod comparison;
mod confirm;
mod image;

use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;

pub(crate) use active::ActiveSourceSnapshot;

/// The source identity recorded in durable stream control. A closed version
/// is held by a source owner. An active backup pins its files and epoch.
#[derive(Clone, Copy)]
pub(super) enum StreamSource {
    Closed(LegacyClosedVersion),
    Active(ActiveSourceSnapshot),
}

impl StreamSource {
    pub(super) fn is_closed(&self) -> bool {
        matches!(self, Self::Closed(_))
    }
}
