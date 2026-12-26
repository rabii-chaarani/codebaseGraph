mod closed_version;
mod ordinary;
mod staging;

pub(crate) use closed_version::LegacyClosedVersion;
pub(crate) use ordinary::{observe_legacy_member_name, observe_legacy_source_version};
pub(crate) use staging::observe_legacy_staging_source_version;
