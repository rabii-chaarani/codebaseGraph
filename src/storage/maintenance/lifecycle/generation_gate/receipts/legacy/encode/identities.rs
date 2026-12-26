use super::LegacyFinal;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::encode::id_put;

pub(super) fn write(b: &mut [u8; 1024], record: &LegacyFinal) {
    for (o, id) in [
        (288, record.scope.root),
        (304, record.scope.coordination),
        (320, record.scope.cohort),
        (336, record.scope.publication_binding),
        (384, record.managed),
        (400, record.writer),
        (416, record.directory),
        (432, record.receipt),
        (448, record.lease),
        (464, record.family),
        (480, record.resource),
        (496, record.manifest_resource),
        (512, record.database.id),
        (568, record.manifest.id),
        (624, record.successor),
        (640, record.successor_origin),
    ] {
        id_put(&mut b[o..o + 16], id);
    }
}
