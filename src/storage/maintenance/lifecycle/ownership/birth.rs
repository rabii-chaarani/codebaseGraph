use std::path::{Path, PathBuf};

use crate::error::NativeError;
use crate::storage::layout::{create_fresh_reference_root, root::FreshReferenceRoot};
use crate::storage::locks::{open_locked, LockMode, WriterLease};

use super::{reference_epoch, ReferenceDomain};

pub(super) struct ReferenceBirth<'a> {
    pub(super) domain: &'a ReferenceDomain,
    pub(super) fresh: &'a FreshReferenceRoot,
    pub(super) writer: &'a WriterLease,
}

/// Seed coverage only at the birth of the selected destination.
pub(crate) fn initialize_fresh_reference_domain(
    domain: &ReferenceDomain,
    fresh: &FreshReferenceRoot,
    writer: &WriterLease,
) -> Result<bool, NativeError> {
    reference_epoch::initialize(ReferenceBirth {
        domain,
        fresh,
        writer,
    })
}

// The callers supply layout-specific provisioning and writer paths lazily.
// Both entry points must acquire the actual destination birth and then the
// exclusive writer before any reference authority can be created.
pub(super) fn initialize_destination(
    destination: Option<&Path>,
    provision: impl FnOnce() -> Result<(), NativeError>,
    writer_path: impl FnOnce() -> PathBuf,
    observe: impl FnOnce() -> Result<ReferenceDomain, NativeError>,
) -> Result<bool, NativeError> {
    let Some(destination) = destination else {
        return Ok(false);
    };
    let Some(fresh) = create_fresh_reference_root(destination)? else {
        return Ok(false);
    };
    provision()?;
    let writer = open_locked(writer_path(), LockMode::Exclusive)?;
    let domain = observe()?;
    // Optional cleanup provenance cannot make ordinary creation fail.
    Ok(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap_or(false))
}
