use crate::storage::maintenance_legacy_bootstrap::{
    PreparedLegacyScope, PreparedLegacyStagingScope,
};

impl PreparedLegacyScope {
    pub(crate) fn publication_recovery_pending(&self) -> bool {
        self.observation
            .as_ref()
            .is_some_and(|observation| observation.recovery.is_some())
    }
}

impl PreparedLegacyStagingScope {
    pub(crate) fn publication_recovery_pending(&self) -> bool {
        self.observation
            .as_ref()
            .is_some_and(|observation| observation.recovery.is_some())
    }
}
