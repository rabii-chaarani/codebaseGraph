use super::{links, Control, BYTES, CURSOR_BYTES, MAGIC};
use crate::storage::maintenance::legacy::guard::checksum;

impl Control {
    pub(in super::super::super) fn encode(&self) -> [u8; BYTES] {
        let mut bytes = [0; BYTES];
        bytes[..8].copy_from_slice(MAGIC);
        bytes[8] = self.mode as u8;
        bytes[9] = self.stage;
        bytes[10] = self.member_len;
        bytes[11] = u8::from(self.cache_started);
        bytes[12..14].copy_from_slice(&self.index.to_le_bytes());
        self.source
            .encode_checkpoint((&mut bytes[16..528]).try_into().unwrap());
        bytes[528..656].copy_from_slice(&self.member);
        bytes[656..664].copy_from_slice(&self.offset.to_le_bytes());
        bytes[664..696].copy_from_slice(&self.frame);
        bytes[696..728].copy_from_slice(&self.key);
        if let Some(stamp) = self.stamp {
            stamp.encode_checkpoint((&mut bytes[728..808]).try_into().unwrap());
        }
        bytes[808..840].copy_from_slice(&self.digest);
        links::write(&mut bytes[840..856], self.parent);
        links::write(&mut bytes[856..872], self.directory);
        bytes[872..872 + CURSOR_BYTES].copy_from_slice(&self.cursor);
        checksum(&mut bytes);
        bytes
    }
}
