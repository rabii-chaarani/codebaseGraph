use crate::storage::maintenance_generation_gate::receipts::origin::format::ORIGIN_BYTES;
use crate::storage::maintenance_generation_gate::receipts::origin::leaf::{BoundLeaf, PAYLOADS};

mod decode;
mod encode;

pub(super) use decode::decode;
pub(super) use encode::encode;

const START: usize = 400;
const SIZE: usize = 112;
