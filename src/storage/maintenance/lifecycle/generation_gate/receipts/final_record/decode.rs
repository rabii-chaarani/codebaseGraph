use crate::storage::maintenance::lifecycle::generation_gate::names::directory::gen_name;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::format::FINAL_BYTES;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::Final;
use crate::storage::maintenance::lifecycle::generation_gate::wire::field::field;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::decode::id_get;
use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::verify::matches as seal_matches;

impl Final {
    pub(crate) fn decode(b: &[u8; FINAL_BYTES]) -> Option<Self> {
        if !format_valid(b) {
            return None;
        }
        let generation = field(b, 32);
        gen_name(&generation, b[16]).ok()?;
        let successor_id = field(b, 296);
        gen_name(&successor_id, b[288]).ok()?;
        if generation == successor_id {
            return None;
        }
        Some(Self {
            generation,
            generation_len: b[16],
            managed: id_get(&b[160..176]),
            directory: id_get(&b[176..192]),
            origin: id_get(&b[192..208]),
            origin_digest: field(b, 208),
            receipt: id_get(&b[240..256]),
            successor: id_get(&b[256..272]),
            successor_origin: id_get(&b[272..288]),
            successor_id,
            successor_len: b[288],
            successor_digest: field(b, 424),
        })
    }
}

fn format_valid(b: &[u8; FINAL_BYTES]) -> bool {
    &b[..8] == b"CGFINAL1"
        && u64::from_le_bytes(field(b, 8)) == 1
        && b[17..32]
            .iter()
            .chain(&b[289..296])
            .chain(&b[456..480])
            .all(|value| *value == 0)
        && seal_matches(b)
}
