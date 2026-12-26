use crate::api::NativeVerifiedGeneration;
use crate::error::NativeError;
use crate::storage::locks::LockMode;
use crate::storage::maintenance::lifecycle::controls::try_begin_root_publication;
use crate::storage::maintenance::lifecycle::generation_gate::error::invalid;
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

use super::locked;

/// The API owns this unforgeable token's construction after full native
/// verification, required recovery and a fresh CURRENT check, under its actual
/// retained writer and actual new-generation read lease.
pub(crate) fn seal_verified_generation(
    verified: &NativeVerifiedGeneration<'_>,
) -> Result<(), NativeError> {
    let layout = verified.layout();
    let writer = verified.writer();
    if !writer.verifies(&layout.writer_lock_path(), LockMode::Exclusive)? {
        return Err(invalid("generation_writer_changed"));
    }
    let domain = ReferenceDomain::managed(layout)?;
    let mutation = ReferenceMutation::begin_in_domain(&domain)?;
    let mut capability = mutation
        .artifact_root_producer_capability()?
        .ok_or_else(|| invalid("generation_producer_scope_untracked"))?;
    let lease = try_begin_root_publication(&mut capability)?
        .ok_or_else(|| invalid("generation_publication_scope_busy"))?;
    locked::publish(verified, &lease)
}
