use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::scope_codec::from_image;
use crate::storage::maintenance::lifecycle::generation_gate::wire::field::field;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::decode::id_get;
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::LegacyClosedFile,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::LegacyFinal,
};

mod generations;
mod header;

impl LegacyFinal {
    pub(crate) fn decode(b: &[u8; 1024]) -> Option<Self> {
        if !header::valid(b) {
            return None;
        }
        let (generation, successor_id) = generations::read(b)?;
        Some(Self {
            generation,
            generation_len: b[16],
            successor_id,
            successor_len: b[17],
            scope: from_image(b, 288),
            managed: id_get(&b[384..400]),
            writer: id_get(&b[400..416]),
            directory: id_get(&b[416..432]),
            receipt: id_get(&b[432..448]),
            lease: id_get(&b[448..464]),
            family: id_get(&b[464..480]),
            resource: id_get(&b[480..496]),
            manifest_resource: id_get(&b[496..512]),
            database: closed_file(b, 512),
            manifest: closed_file(b, 568),
            successor: id_get(&b[624..640]),
            successor_origin: id_get(&b[640..656]),
            successor_digest: field(b, 656),
            operation: field(b, 688),
            native_lock: (b[720] == 1).then(|| id_get(&b[728..744])),
        })
    }
}

fn closed_file(bytes: &[u8; 1024], offset: usize) -> LegacyClosedFile {
    LegacyClosedFile {
        id: id_get(&bytes[offset..offset + 16]),
        len: u64::from_le_bytes(field(bytes, offset + 16)),
        stamp_digest: field(bytes, offset + 24),
    }
}
