//! Joined-worker legacy orchestration. Only prebound short work enters the real
//! execution permit; source/profile preparation and disposal remain offpermit.
mod bootstrap;
mod dispatch;
mod native;
mod staging_job;
mod state;
mod work;

#[cfg(test)]
use bootstrap::active::active_generation;
pub(crate) use bootstrap::prepare_bootstrap_work;
pub(crate) use dispatch::prepare_work;
pub(crate) use native::prepare_native_work;
#[cfg(test)]
use staging_job::next_staging_payload;
pub(crate) use staging_job::{
    staging_metadata, staging_origin, LegacyStagingCohortDone, LegacyStagingCohortLeaf,
};
use staging_job::{StagingJob, StagingWork};
pub(crate) use work::finish_work;

use crate::storage::{
    inventory::MaintenanceTarget,
    maintenance::{
        collection::{candidate::CandidateReport, scheduler::LegacyQuiescenceConfirmation},
        lifecycle::generation_gate::receipts::origin::name::ORIGIN_NAME,
    },
};
use crate::storage::{
    locks::{
        self, FixedControlError, FixedControlKind, FixedControlProblem, FixedFileStamp,
        RootedDirectory,
    },
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox, MemoryReservation, MutationGrant},
        legacy::{
            bootstrap as source,
            bootstrap::{LegacyClosedVersion, LegacyScope, LegacySourceOwner, PreparedLegacyScope},
        },
        lifecycle::{
            admission::{prepare_canonical, PreparedTargetBinding},
            ownership::{ReferenceDomain, ReferenceEpoch},
        },
    },
};
use std::path::PathBuf;
#[track_caller]
fn invalid() -> FixedControlError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!(
            "legacy preparation invalid at {}",
            std::panic::Location::caller()
        );
    }
    FixedControlError::Invalid(FixedControlProblem::InvalidRecord)
}
#[derive(Default)]
pub(crate) struct LegacyPreparationState {
    interest: bool,
    operator_required: bool,
    request_metadata: Option<(
        u64,
        Option<crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource>,
    )>,
    staging: Option<MemoryBox<StagingJob>>,
    native: crate::storage::maintenance::legacy::generations_engine::LegacyNativePreparationState,
}
enum Action {
    Native(MemoryBox<crate::storage::maintenance::legacy::generations_engine::LegacyNativeWork>),
    Pending,
    Staging(MemoryBox<StagingWork>),
    Enrollment(EnrollmentWork),
    Administration(AdministrativeWork),
}
struct EnrollmentWork {
    scope: MemoryBox<PreparedLegacyScope>,
    owner: Option<LegacySourceOwner>,
    needs_confirmation: bool,
}
struct AdministrativeWork {
    enrollment: EnrollmentWork,
    coverage: Option<
        MemoryBox<crate::storage::maintenance::lifecycle::ownership::PreparedLegacyCoverage>,
    >,
    covered: bool,
}

type Preparation = Result<Option<MemoryBox<LegacyWork>>, FixedControlError>;

pub(crate) struct LegacyWork {
    action: Action,
    memory: CleanupMemory,
    report: CandidateReport,
    _floor: MemoryReservation,
}
pub(crate) fn is_legacy_payload(payload: &[u8]) -> bool {
    payload.starts_with(b"CGLEG001") || payload.starts_with(b"CGLGEN01")
}
use crate::storage::maintenance::legacy::{staging, stream};

#[allow(clippy::too_many_arguments)]
#[cfg(test)]
mod tests;
