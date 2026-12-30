use super::FixturePublication;
use crate::error::NativeError;
use crate::storage::locks::LockMode;
use crate::storage::maintenance::lifecycle::controls::try_begin_root_publication;
use crate::storage::maintenance::lifecycle::generation_gate::error::invalid;
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

use super::locked;

pub(in crate::storage) fn seal_fixture(
    layout: &crate::storage::layout::managed::ManagedLayout,
    session: &crate::storage::managed::ManagedWriteSession,
    generation: &str,
) -> Result<(), NativeError> {
    let verified = &FixturePublication {
        layout,
        session,
        generation,
    };
    let layout = verified.layout;
    let writer = verified.session.writer_lease()?;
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
