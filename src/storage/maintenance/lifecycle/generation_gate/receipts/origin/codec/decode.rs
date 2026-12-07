use crate::storage::maintenance::lifecycle::generation_gate::names::directory::gen_name;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::format::ORIGIN_BYTES;
use crate::storage::maintenance::lifecycle::generation_gate::wire::field::field;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::decode::id_get;
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaves,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::model::Origin,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::scope_codec::from_image,
};

mod header;

impl Origin {
    pub(crate) fn decode(b: &[u8; ORIGIN_BYTES]) -> Option<Self> {
        if !header::valid(b) {
            return None;
        }
        let generation = field(b, 32);
        let generation_len = b[16];
        gen_name(&generation, generation_len).ok()?;
        Some(Self {
            generation,
            generation_len,
            scope: from_image(b, 160),
            managed: id_get(&b[256..272]),
            writer: id_get(&b[272..288]),
            directory: id_get(&b[288..304]),
            receipt: id_get(&b[304..320]),
            operation: field(b, 320),
            lease: id_get(&b[352..368]),
            family: id_get(&b[368..384]),
            resource: id_get(&b[384..400]),
            manifest_resource: id_get(&b[1744..1760]),
            native_lock: (b[1760] == 1).then(|| id_get(&b[1768..1784])),
            leaves: leaves::decode(b)?,
        })
    }
}
