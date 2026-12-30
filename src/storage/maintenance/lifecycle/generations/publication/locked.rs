use super::FixturePublication;
use crate::error::NativeError;
use crate::storage::layout::managed::current::read_current;
use crate::storage::maintenance::lifecycle::controls::RootPublicationLease;
use crate::storage::maintenance::lifecycle::generation_gate::error::invalid;

use super::{origin, predecessor, scope};

mod selection;

pub(super) fn publish(
    verified: &FixturePublication<'_>,
    lease: &RootPublicationLease<'_, '_>,
) -> Result<(), NativeError> {
    let layout = verified.layout;
    let selected = selection::observe(layout.storage_root(), verified.generation)?;
    let successor = origin::ensure(
        &selected.directory,
        selected.root.identity(),
        (selected.id, selected.len),
        scope::observe(lease, &layout.writer_lock_path()),
    )?;
    if let Some(previous) = verified
        .session
        .base_generation
        .as_ref()
        .map(|prior| prior.generation_id.as_str())
    {
        predecessor::close(&selected.root, previous, &successor)?;
    }
    if read_current(&selected.root)?.2 != selected.current || !lease.revalidate_existing()? {
        return Err(invalid("generation_verified_publication_changed"));
    }
    Ok(())
}
