use super::*;
impl StorageExecution {
    pub(in crate::api::materialization) fn storage_format(&self) -> &'static str {
        match self {
            Self::Direct { .. } => "direct",
            Self::Managed { .. } => "managed_v2",
        }
    }

    pub(in crate::api::materialization) fn active_generation(&self) -> Option<String> {
        match self {
            Self::Direct { .. } => None,
            Self::Managed { session, .. } => session
                .base_generation
                .as_ref()
                .map(|generation| generation.generation_id.clone()),
        }
    }
}
