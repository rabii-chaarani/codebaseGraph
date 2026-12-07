mod id;
#[cfg(test)]
mod relation;

use super::super::{StagingIssue, StagingProfile};
use crate::storage::maintenance::legacy::association::staging_endpoint_allowed;

pub(super) use id::id_literal;
#[cfg(test)]
pub(super) use relation::validate_relation;

pub(super) fn role(profile: StagingProfile) -> Result<&'static [u8], StagingIssue> {
    if !staging_endpoint_allowed(profile.table, profile.from, profile.to) {
        return Err(StagingIssue::Unknown);
    }
    if profile.table >= 87 {
        Ok(b"target")
    } else {
        Ok(b"source")
    }
}
