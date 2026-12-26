use std::fs;

use crate::error::NativeError;
use crate::storage::locks::file_identity;

use super::super::super::{directory_identity, invalid};
use super::DatabaseUseLease;

pub(super) fn matches(lease: &DatabaseUseLease) -> Result<bool, NativeError> {
    let parent = lease
        .resource
        .parent()
        .ok_or_else(|| invalid("database_parent_missing"))?;
    let addressed = fs::canonicalize(parent)?;
    Ok(file_identity(&lease.parent_pin)? == lease.parent_identity
        && directory_identity(&lease.parent)? == lease.parent_identity
        && directory_identity(&addressed)? == lease.parent_identity)
}
