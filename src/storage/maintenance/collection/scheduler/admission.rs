#[cfg(test)]
use super::DriverError;

/// Only this interface may acquire the existing actual dispatcher slot. Its permit
/// must release admission on Drop and cannot contain any advisory/bulk work.
pub(crate) trait MaintenanceAdmission: Send + Sync + 'static {
    type Permit;
    fn try_acquire(&self) -> Option<Self::Permit>;
    fn stop_admission(&self);

    // Integration fixtures exercise the post-disposal dispatcher seam;
    // shipping recovery remains in the actual producer/read entry points.
    #[cfg(test)]
    fn run_recovery(
        &self,
        _operation: &mut dyn FnMut() -> Result<(), DriverError>,
    ) -> Result<bool, DriverError> {
        Ok(false)
    }
}
