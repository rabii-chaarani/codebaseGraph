mod read;

use crate::storage::locks::FileIdentity;

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) struct Coordination {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) identity:
        FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) incarnation:
        Option<[u8; 32]>,
}
