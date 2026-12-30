use super::*;
impl OperationRequest {
    pub fn operation_name(&self) -> &str {
        match self {
            Self::Materialize(_) => "materialize",
            Self::Plan(_) => "plan",
            Self::Setup(_) | Self::Reinstall(_) | Self::Uninstall(_) | Self::InstallMcp(_) => {
                self.lifecycle_name()
            }
            Self::Refresh(_) => "refresh",
        }
    }
}
