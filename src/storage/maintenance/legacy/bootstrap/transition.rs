mod ordinary;
mod plan;
mod record;
mod retain;
mod staging;
mod take;

pub(crate) use ordinary::begin_legacy_retirement;
#[cfg(test)]
pub(crate) use staging::abort_legacy_staging_preparation;
pub(crate) use staging::{
    begin_legacy_staging_retirement, finish_legacy_staging_cohort, reopen_completed_legacy_staging,
};
