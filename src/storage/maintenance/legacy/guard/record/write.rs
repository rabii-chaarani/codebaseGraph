use super::super::{record::image::RECORD_BYTES, wire::id};
use super::Record;

impl Record {
    pub(in crate::storage) fn encode(self) -> [u8; RECORD_BYTES] {
        let mut out = [0; RECORD_BYTES];
        out[..8].copy_from_slice(b"CGLGR002");
        out[8] = self.phase as u8;
        out[9] = flags(&self);
        out[10..12].copy_from_slice(&(self.member_len as u16).to_le_bytes());
        out[16..24].copy_from_slice(&self.version.to_le_bytes());
        id(&mut out[24..40], self.member);
        encode_stamps(&mut out, &self);
        id(&mut out[200..216], self.cache);
        id(&mut out[216..232], self.root_use);
        out[232..264].copy_from_slice(&self.confirmation);
        out[264..296].copy_from_slice(&self.job);
        out[296..424].copy_from_slice(&self.member_name);
        out[424..432].copy_from_slice(&self.operator_generation.to_le_bytes());
        if let Some(source) = self.root_default_source {
            source.encode_checkpoint((&mut out[512..1024]).try_into().unwrap());
        }
        out
    }
}

fn flags(record: &Record) -> u8 {
    u8::from(record.freeze_cache)
        | (u8::from(record.database.is_some()) << 1)
        | (u8::from(record.manifest.is_some()) << 2)
        | (u8::from(record.operator_pending) << 3)
        | (u8::from(record.pending_source_stamp.is_some()) << 4)
        | (u8::from(record.root_default_source.is_some()) << 5)
}

fn encode_stamps(out: &mut [u8; RECORD_BYTES], record: &Record) {
    for (offset, stamp) in [
        (40, record.database),
        (120, record.manifest),
        (432, record.pending_source_stamp),
    ] {
        if let Some(stamp) = stamp {
            stamp.encode_checkpoint((&mut out[offset..offset + 80]).try_into().unwrap());
        }
    }
}
