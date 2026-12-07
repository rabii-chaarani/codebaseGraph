use crate::storage::maintenance::lifecycle::generation_gate::receipts::closed::ClosedReceipts;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::images::ReceiptSlices;

pub(in crate::storage::maintenance::lifecycle::generations) struct BoundProof<'a> {
    pub(in crate::storage::maintenance::lifecycle::generations) records: ClosedReceipts,
    pub(in crate::storage::maintenance::lifecycle::generations) images: ReceiptSlices<'a>,
    pub(in crate::storage::maintenance::lifecycle::generations) source_epoch: u64,
}
