use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::generation_gate::gate::bootstrap::initialize_fresh_generation_gate;
use crate::storage::maintenance::lifecycle::workspace_gate::initialize_fresh_workspace_gate;

use super::super::super::{reference_worker_path, ArtifactUseLease, ReferenceBirth};
use super::authority;

mod worker;

pub(super) fn initialize(
    birth: &ReferenceBirth<'_>,
    root_use: &ArtifactUseLease,
    incarnation: [u8; 32],
) -> Result<bool, NativeError> {
    let ReferenceBirth {
        domain,
        fresh,
        writer,
    } = birth;
    let destination = RootedDirectory::open(fresh.path(), fresh.identity())?;
    worker::initialize(&destination, &reference_worker_path(domain))?;
    let Some(creation) = authority::capture(domain, root_use, incarnation) else {
        return Ok(false);
    };
    if initialize_fresh_workspace_gate(fresh, writer, &creation).is_err() {
        return Ok(false);
    }
    // Cleanup activation is optional during primary publication, but a
    // failed generation gate must prevent a covered epoch from being seeded.
    Ok(
        domain.scope.kind != 1
            || initialize_fresh_generation_gate(fresh, writer, &creation).is_ok(),
    )
}
