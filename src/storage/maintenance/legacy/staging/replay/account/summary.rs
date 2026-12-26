use super::super::summary::ReplaySummary;
use super::{Account, Digest};

impl Account {
    pub(in crate::storage::maintenance::legacy::staging::replay) fn summary(self) -> ReplaySummary {
        ReplaySummary {
            payloads: self.payloads,
            rows: self.rows,
            digest: self.digest.finalize().into(),
        }
    }
}
