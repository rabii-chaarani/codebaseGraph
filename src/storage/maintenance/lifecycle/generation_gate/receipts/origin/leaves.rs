use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::count::PAYLOADS,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaf::BoundLeaf,
};

mod decode;
mod encode;

pub(super) use decode::decode;
pub(super) use encode::encode;

const START: usize = 400;
const SIZE: usize = 112;
