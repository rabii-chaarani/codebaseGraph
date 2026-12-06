use super::super::files::exact::read_exact;
use crate::error::NativeError;
use std::fs::File;
use {
    crate::storage::locks::file_identity, crate::storage::locks::FileIdentity,
    crate::storage::locks::RootedDirectory,
};
use {
    crate::storage::maintenance::lifecycle::controls::PublisherBinding,
    crate::storage::maintenance::lifecycle::controls::BINDING_BYTES,
    crate::storage::maintenance::lifecycle::controls::BINDING_NAME,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_NAME,
};

pub(super) fn open(
    root: &RootedDirectory,
    coordination: FileIdentity,
    incarnation: [u8; 32],
) -> Result<Option<(File, PublisherBinding)>, NativeError> {
    let file = root.open_readonly_file(BINDING_NAME)?;
    let binding = PublisherBinding::decode(&read_exact::<BINDING_BYTES>(&file)?).map_err(|_| {
        NativeError::InvalidInput("artifact_origin_publisher_binding_unknown".into())
    })?;
    if binding.root != root.identity()
        || binding.coordination != coordination
        || binding.incarnation != incarnation
    {
        return Ok(None);
    }
    let selector = root.open_readonly_file(SELECTOR_NAME)?;
    Ok((file_identity(&selector)? == binding.selector).then_some((file, binding)))
}
