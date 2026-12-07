mod automatic;
mod confirmed;

pub(crate) use automatic::with_legacy_enrollment_automatic;
pub(crate) use confirmed::{with_legacy_enrollment, with_legacy_enrollment_in_cohort};
