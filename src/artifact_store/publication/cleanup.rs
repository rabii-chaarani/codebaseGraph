use super::*;
pub(super) fn cleanup_created(
    root: &crate::storage::locks::RootedDirectory,
    temp: &crate::storage::locks::RootedDirectory,
    name: &[u8],
    payload: crate::storage::locks::FileIdentity,
    receipt: Option<crate::storage::locks::FileIdentity>,
) {
    let _ = temp.unlink_file(ENVELOPE_FILE_NAME.as_bytes(), payload);
    if let Some(receipt) = receipt {
        let _ = temp.unlink_file(
            crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME,
            receipt,
        );
    }
    let _ = temp.sync_namespace();
    let _ = root.remove_empty_directory(name, temp.identity());
    let _ = root.sync_namespace();
}
