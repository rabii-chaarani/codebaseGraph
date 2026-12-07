use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use crate::storage::maintenance::lifecycle::generation_gate::names::directory::gen_name;
use crate::storage::maintenance::lifecycle::generation_gate::retirement::grant::grant_error;
use crate::storage::maintenance::lifecycle::generation_gate::retirement::RemovedGeneration;

pub(super) fn remove(
    namespace: FileIdentity,
    root: &RootedDirectory,
    directory: &RootedDirectory,
    generation: &[u8; 128],
    generation_len: u8,
    expected: FileIdentity,
    grant: &mut MutationGrant,
) -> Result<RemovedGeneration, NativeError> {
    grant.check_time().map_err(grant_error)?;
    directory.sync_namespace()?;
    let generations = root.open_directory(b"generations")?;
    if generations.identity() != namespace {
        return Err(NativeError::InvalidInput(
            "generation_namespace_replaced".into(),
        ));
    }
    let (name, n) = gen_name(generation, generation_len)?;
    grant.check_time().map_err(grant_error)?;
    generations.remove_empty_directory(&name[..n], expected)?;
    generations.sync_namespace()?;
    Ok(RemovedGeneration {
        _directory: expected,
    })
}
