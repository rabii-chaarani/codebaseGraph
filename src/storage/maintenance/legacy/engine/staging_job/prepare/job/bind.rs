mod prepare;

use super::super::super::super::{LegacyClosedVersion, LegacySourceOwner};
use super::{source, MemoryBox};

pub(super) struct Observed {
    pub(super) scope: MemoryBox<source::PreparedLegacyStagingScope>,
    pub(super) owner: Option<LegacySourceOwner>,
    pub(super) actual: Option<LegacyClosedVersion>,
}
