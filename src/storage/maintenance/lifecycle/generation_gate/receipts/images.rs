use super::final_record::format::FINAL_BYTES;
use super::origin::format::ORIGIN_BYTES;

#[derive(Clone, Copy)]
pub(crate) struct ReceiptImages {
    pub(crate) origin: [u8; ORIGIN_BYTES],
    pub(crate) final_record: [u8; FINAL_BYTES],
}

#[derive(Clone, Copy)]
pub(crate) struct ReceiptSlices<'a> {
    pub(crate) origin: &'a [u8; ORIGIN_BYTES],
    pub(crate) final_record: &'a [u8; FINAL_BYTES],
}

impl ReceiptImages {
    pub(crate) fn as_slices(&self) -> ReceiptSlices<'_> {
        ReceiptSlices {
            origin: &self.origin,
            final_record: &self.final_record,
        }
    }
}

impl ReceiptSlices<'_> {
    pub(crate) fn copy_images(&self) -> ReceiptImages {
        ReceiptImages {
            origin: *self.origin,
            final_record: *self.final_record,
        }
    }
}
