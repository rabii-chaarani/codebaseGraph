use crate::storage::maintenance::legacy::engine::{
    invalid, CleanupMemory, FixedControlError, MaintenanceTarget,
};

use crate::storage::maintenance::inspection::projection::project_binding;

mod direct;
mod managed;
mod staged;

/// Paths signal operator interest. Eligibility depends on later source proof.
#[inline(never)]
pub(super) fn operator_interest(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<bool, FixedControlError> {
    let _floor = memory.reserve(65536).map_err(FixedControlError::Resource)?;
    let configured = project_binding(target, memory).map_err(|_| invalid())?;
    if configured.direct.is_some() {
        return Ok(false);
    }
    if staged::check(&target.state_root, cancel)? {
        return Ok(true);
    }
    if cancel() {
        return Ok(false);
    }
    if direct::check(target, memory)? {
        return Ok(true);
    }
    managed::check(&configured.storage, cancel)
}
