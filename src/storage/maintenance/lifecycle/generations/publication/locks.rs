use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::files::native_lock::observe_native_lock;
use {
    crate::storage::maintenance::lifecycle::generation_gate::names::resource::resource_name,
    crate::storage::maintenance::lifecycle::generation_gate::names::resource::resource_name_for,
};

pub(in crate::storage::maintenance::lifecycle::generations::publication) struct Controls {
    pub(in crate::storage::maintenance::lifecycle::generations::publication) lease: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::generations::publication) family: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::generations::publication) resource: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::generations::publication) manifest: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::generations::publication) native:
        Option<FileIdentity>,
}

pub(in crate::storage::maintenance::lifecycle::generations::publication) fn read(
    directory: &RootedDirectory,
) -> Result<Controls, NativeError> {
    Ok(Controls {
        lease: identity(directory, b"lease.lock")?,
        family: identity(directory, b".database-use-family.lock")?,
        resource: identity(directory, &resource_name())?,
        manifest: identity(directory, &resource_name_for(b"manifest.json"))?,
        native: observe_native_lock(directory)?,
    })
}

fn identity(directory: &RootedDirectory, name: &[u8]) -> Result<FileIdentity, NativeError> {
    file_identity(&directory.open_readonly_file(name)?)
}
