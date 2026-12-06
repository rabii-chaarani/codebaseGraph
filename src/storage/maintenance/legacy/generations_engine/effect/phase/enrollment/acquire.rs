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
    let (_, owner) = if let Some(cohort) = job.cohort.as_ref() {
        source::with_legacy_enrollment_in_cohort(
            &mut job.scope,
            cohort,
            app.grant,
            app.memory,
            apply,
        )?
    } else {
        source::with_legacy_enrollment_automatic(
            &mut job.scope,
            job.automatic.as_mut().ok_or_else(invalid)?,
            app.grant,
            app.memory,
            apply,
        )?
    };
    Ok(owner)
}
