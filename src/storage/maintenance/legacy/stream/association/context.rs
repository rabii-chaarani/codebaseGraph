mod canonical;
pub(in crate::storage::maintenance::legacy::stream) mod scope;

use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::CleanupMemory;
pub(in crate::storage) use scope::AssociationScope;

pub(crate) struct AssociationRequest<'a> {
    pub(crate) target: &'a MaintenanceTarget,
    pub(crate) scope: AssociationScope<'a>,
    pub(crate) memory: &'a CleanupMemory,
    pub(crate) cancel: &'a dyn Fn() -> bool,
}
