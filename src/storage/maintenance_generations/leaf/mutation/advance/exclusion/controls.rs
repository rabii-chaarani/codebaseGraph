use crate::storage::locks::{FileIdentity, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance_admission::AdmissionError;
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_generation_gate::names::resource::resource_name;
use crate::storage::maintenance_generations::writer;

pub(in crate::storage::maintenance_generations::leaf::mutation::advance) fn names(
    resource: &[u8; 83],
) -> [&[u8]; 3] {
    [b"lease.lock", b".database-use-family.lock", resource]
}

pub(super) fn acquire(
    directory: &RootedDirectory,
    ids: [FileIdentity; 3],
    grant: &mut MutationGrant,
) -> Result<[FixedLockedFile; 3], AdmissionError> {
    let resource = resource_name();
    let [lease, family, resource] = names(&resource);
    Ok([
        lock(directory, lease, ids[0], grant)?,
        lock(directory, family, ids[1], grant)?,
        lock(directory, resource, ids[2], grant)?,
    ])
}

fn lock(
    directory: &RootedDirectory,
    name: &[u8],
    id: FileIdentity,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, AdmissionError> {
    grant.check_time()?;
    writer::lock(directory, name, id)
}
