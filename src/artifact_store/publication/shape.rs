use super::*;
pub(super) fn verify_created_shape(
    directory: &crate::storage::locks::RootedDirectory,
    payload: crate::storage::locks::FileIdentity,
    receipt: Option<crate::storage::locks::FileIdentity>,
) -> Result<(), NativeError> {
    let mut bytes = [0; 4096];
    let mut found_payload = false;
    let mut found_receipt = false;
    directory.visit_entries(&mut bytes, &mut |name| {
        let expected = if name == ENVELOPE_FILE_NAME.as_bytes() {
            found_payload = true;
            Some(payload)
        } else if name == crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME {
            found_receipt = true;
            receipt
        } else {
            None
        };

        super::entry::verify(directory, name, expected)
    })?;
    if !found_payload || found_receipt != receipt.is_some() {
        return Err(NativeError::InvalidInput(
            "artifact_created_leaf_changed".into(),
        ));
    }
    Ok(())
}
