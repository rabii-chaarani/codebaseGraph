use crate::storage::maintenance::lifecycle::generation_gate::gate::binding::GateBinding;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::scope_codec::from_image;
use crate::storage::maintenance::lifecycle::generation_gate::wire::field::field;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::decode::id_get;
use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::verify::matches as seal_matches;

impl GateBinding {
    pub(in crate::storage::maintenance::lifecycle::generation_gate) fn decode(
        b: &[u8; 512],
    ) -> Option<Self> {
        if &b[..8] != b"CGGGATE1"
            || u64::from_le_bytes(field(b, 8)) != 1
            || b[272..480].iter().any(|v| *v != 0)
            || !seal_matches(b)
            || b[208..240].iter().all(|v| *v == 0)
        {
            return None;
        }
        Some(Self {
            managed: id_get(&b[16..32]),
            gate: id_get(&b[32..48]),
            data: [id_get(&b[48..64]), id_get(&b[64..80])],
            selector: id_get(&b[80..96]),
            binding: id_get(&b[96..112]),
            parent: from_image(b, 112),
            nonce: field(b, 208),
            generations: id_get(&b[240..256]),
            writer: id_get(&b[256..272]),
        })
    }
}
