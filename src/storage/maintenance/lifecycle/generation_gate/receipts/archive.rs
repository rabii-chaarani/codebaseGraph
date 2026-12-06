use super::images::{ReceiptImages, ReceiptSlices};
use super::origin::model::Origin;

#[derive(Clone, Copy)]
pub(crate) struct GenerationReceipts {
    pub(crate) origin: Origin,
    pub(crate) images: ReceiptImages,
}

#[derive(Clone, Copy)]
pub(crate) struct GenerationReceiptRefs<'a> {
    pub(crate) origin: &'a Origin,
    pub(crate) images: ReceiptSlices<'a>,
}

impl GenerationReceipts {
    pub(crate) fn as_refs(&self) -> GenerationReceiptRefs<'_> {
        GenerationReceiptRefs {
            origin: &self.origin,
            images: self.images.as_slices(),
        }
    }
}

impl GenerationReceiptRefs<'_> {
    pub(crate) fn snapshot(self) -> GenerationReceipts {
        GenerationReceipts {
            origin: *self.origin,
            images: self.images.copy_images(),
        }
    }
}

use super::final_record::format::FINAL_BYTES;
use super::origin::format::ORIGIN_BYTES;

pub(crate) const fn observation_bytes(origin_records: usize) -> usize {
    ORIGIN_BYTES * 3 + FINAL_BYTES * 3 + std::mem::size_of::<Origin>() * origin_records
}
