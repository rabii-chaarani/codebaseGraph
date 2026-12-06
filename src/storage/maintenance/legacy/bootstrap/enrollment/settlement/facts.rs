use crate::storage::maintenance::lifecycle::controls::CommitFact;
use {
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::Record,
};

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) struct Accepted {
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) binding: Binding,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) record: Record,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) commit: CommitFact,
}
