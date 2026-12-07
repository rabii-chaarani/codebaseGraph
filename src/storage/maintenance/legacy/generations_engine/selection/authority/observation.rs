use super::{ActiveSource, MemoryBox, Search, Site};
use {
    crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

mod enrollment;
mod prepare;
pub(in super::super::super) mod source;

pub(super) use prepare::prepare;

pub(super) struct ObservedScope {
    pub(super) scope: MemoryBox<PreparedLegacyScope>,
    pub(super) active: ActiveSource,
    pub(super) site: Site,
    version: Option<LegacyClosedVersion>,
    recovering: bool,
}
