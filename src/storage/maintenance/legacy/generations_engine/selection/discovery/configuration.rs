use super::super::LegacyNativeScope;
use super::Search;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::invalid;
use {
    crate::storage::maintenance::inspection::projection::project_binding,
    crate::storage::maintenance::inspection::projection::BoundConfiguration,
};

impl Search<'_> {
    pub(in super::super) fn configuration(&self) -> Result<BoundConfiguration, FixedControlError> {
        project_binding(self.target, self.memory).map_err(|_| invalid())
    }

    pub(in super::super) fn is_direct(&self) -> bool {
        match self.mode {
            LegacyNativeScope::DefaultDirect => true,
            LegacyNativeScope::ManagedGeneration => false,
        }
    }
}
