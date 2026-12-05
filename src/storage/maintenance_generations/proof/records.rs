use crate::storage::maintenance_generation_gate::receipts::closed::ClosedReceipts;
use crate::storage::maintenance_generation_gate::receipts::images::ReceiptSlices;

pub(in crate::storage::maintenance_generations) struct BoundProof<'a> {
    pub(in crate::storage::maintenance_generations) records: ClosedReceipts,
    pub(in crate::storage::maintenance_generations) images: ReceiptSlices<'a>,
    pub(in crate::storage::maintenance_generations) source_epoch: u64,
}
