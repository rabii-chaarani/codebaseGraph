use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::generation_gate::files::exact::exact;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::format::FINAL_BYTES;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::name::FINAL_NAME;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::format::ORIGIN_BYTES;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::name::ORIGIN_NAME;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

pub(super) fn verify(
    directory: &RootedDirectory,
    scratch: &RemovalScratch,
) -> Result<(), NativeError> {
    if exact::<ORIGIN_BYTES>(&directory.open_readonly_file(ORIGIN_NAME)?)? != scratch.origin_image
        || exact::<FINAL_BYTES>(&directory.open_readonly_file(FINAL_NAME)?)? != scratch.final_image
    {
        return Err(NativeError::InvalidInput(
            "generation_removal_receipt_changed".into(),
        ));
    }
    Ok(())
}
