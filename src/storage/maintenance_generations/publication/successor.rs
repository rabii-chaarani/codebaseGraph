use crate::storage::maintenance_generation_gate::receipts::origin::owner::OriginOwner;

mod from_origin;
pub(super) mod receipt;

pub(super) struct Successor {
    pub(super) receipt: receipt::SuccessorReceipt,
    pub(super) owner: OriginOwner,
}
