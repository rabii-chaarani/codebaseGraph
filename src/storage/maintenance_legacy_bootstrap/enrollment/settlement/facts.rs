use crate::storage::maintenance_controls::CommitFact;
use crate::storage::maintenance_legacy_guard::{Binding, Record};

pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) struct Accepted {
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) binding: Binding,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) record: Record,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) commit: CommitFact,
}
