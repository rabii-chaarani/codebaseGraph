use super::Origin;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::format::ORIGIN_BYTES;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::encode::id_put;

pub(super) fn write(b: &mut [u8; ORIGIN_BYTES], record: &Origin) {
    for (o, id) in [
        (160, record.scope.root),
        (176, record.scope.coordination),
        (192, record.scope.cohort),
        (208, record.scope.publication_binding),
        (256, record.managed),
        (272, record.writer),
        (288, record.directory),
        (304, record.receipt),
        (352, record.lease),
        (368, record.family),
        (384, record.resource),
    ] {
        id_put(&mut b[o..o + 16], id);
    }
}
