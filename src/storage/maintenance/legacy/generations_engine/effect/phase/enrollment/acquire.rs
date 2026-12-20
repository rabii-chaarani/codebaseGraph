use super::{source, Application, FixedControlError, LegacyEnrollmentAuthority};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;
use crate::storage::maintenance::legacy::generations_engine::invalid;

pub(super) fn enroll(
    app: &mut Application<'_>,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<(), FixedControlError>,
) -> Result<LegacySourceOwner, FixedControlError> {
    let job = &mut app.job;
    let request = if let Some(cohort) = job.cohort.as_ref() {
        source::enrollment_request::cohort(cohort)
    } else {
        source::enrollment_request::automatic(job.automatic.as_mut().ok_or_else(invalid)?)
    };
    let (_, owner) =
        source::with_legacy_enrollment(&mut job.scope, request, app.grant, app.memory, apply)?;
    Ok(owner)
}
