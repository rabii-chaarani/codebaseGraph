use super::{LegacyStreamKind, StreamIdentity};

impl StreamIdentity {
    pub(in crate::storage::maintenance::legacy::stream) fn is_staging(&self) -> bool {
        self.kind == LegacyStreamKind::Staging
    }

    pub(in crate::storage::maintenance::legacy::stream) fn is_backup(&self) -> bool {
        self.kind == LegacyStreamKind::Backup
    }

    pub(in crate::storage::maintenance::legacy::stream) fn is_association(&self) -> bool {
        self.kind == LegacyStreamKind::Association
    }
}
