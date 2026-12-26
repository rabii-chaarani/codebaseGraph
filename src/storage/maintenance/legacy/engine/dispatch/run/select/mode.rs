use super::{stream, LegacyNativeScope, MaintenanceTarget, Observed};
use crate::storage::locks::path_identity;

impl Observed {
    pub(in crate::storage::maintenance::legacy::engine::dispatch::run) fn native_mode(
        &self,
        target: &MaintenanceTarget,
    ) -> Option<LegacyNativeScope> {
        if let Some(mode) = self.native_mode {
            return Some(mode);
        }
        let header = self
            .header
            .as_ref()
            .filter(|header| header.kind() == stream::LegacyStreamKind::Association)?;
        if header.source_version().is_some_and(|source| {
            path_identity(&target.state_root).ok() == Some(source.root_identity())
        }) {
            Some(LegacyNativeScope::DefaultDirect)
        } else {
            Some(LegacyNativeScope::ManagedGeneration)
        }
    }
}
