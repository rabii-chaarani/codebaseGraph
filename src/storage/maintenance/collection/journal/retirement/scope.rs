use super::{RootOriginBinding, RETIREMENT_FRAME_BYTES};
use crate::storage::maintenance::collection::journal::record;

pub(super) fn encode(b: &mut [u8; RETIREMENT_FRAME_BYTES], scope: &RootOriginBinding) {
    for (offset, id) in [
        (120, scope.root),
        (136, scope.coordination),
        (152, scope.cohort),
        (168, scope.publication_binding),
    ] {
        record::write_identity(b, offset, id);
    }
    b[184..216].copy_from_slice(&scope.incarnation);
}

pub(super) fn decode(b: &[u8; RETIREMENT_FRAME_BYTES]) -> RootOriginBinding {
    RootOriginBinding {
        root: record::read_identity(b, 120),
        coordination: record::read_identity(b, 136),
        cohort: record::read_identity(b, 152),
        publication_binding: record::read_identity(b, 168),
        incarnation: b[184..216].try_into().unwrap(),
    }
}
