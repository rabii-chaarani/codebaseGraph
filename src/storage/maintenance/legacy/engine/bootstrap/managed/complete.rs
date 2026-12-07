use super::super::super::work;
use super::coverage;
use crate::storage::maintenance::legacy::engine::{
    Action, AdministrativeWork, CleanupMemory, EnrollmentWork, MemoryBox, Preparation,
    PreparedLegacyScope,
};
use std::path::Path;

pub(super) fn prepare(
    storage: &Path,
    scope: MemoryBox<PreparedLegacyScope>,
    needs_confirmation: bool,
    memory: &CleanupMemory,
) -> Preparation {
    let coverage = coverage::prepare(storage, memory)?;
    let enrollment = EnrollmentWork {
        scope,
        needs_confirmation,
        owner: None,
    };
    work::pending(
        Action::Administration(AdministrativeWork {
            enrollment,
            coverage,
            covered: false,
        }),
        memory,
    )
    .map(Some)
}
