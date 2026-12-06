use super::{ActiveSource, MemoryBox, Search, Site};
use crate::storage::maintenance_legacy_bootstrap::{LegacyClosedVersion, PreparedLegacyScope};

mod enrollment;
mod prepare;
mod source;

pub(super) use prepare::prepare;

pub(super) struct ObservedScope {
    pub(super) scope: MemoryBox<PreparedLegacyScope>,
    pub(super) active: ActiveSource,
    pub(super) site: Site,
    version: Option<LegacyClosedVersion>,
    recovering: bool,
}
