mod fields;

use super::super::LegacyClosedVersion;
use super::MAGIC;
use crate::storage::maintenance::legacy::guard::checksum;

impl LegacyClosedVersion {
    pub(crate) fn encode_checkpoint(&self, out: &mut [u8; 512]) {
        out.fill(0);
        out[..8].copy_from_slice(MAGIC);
        out[8] = self.phase as u8;
        out[9] = u8::from(self.database.is_some()) | (u8::from(self.manifest.is_some()) << 1);
        fields::write(self, out);
        if let Some(stamp) = self.database {
            stamp.encode_checkpoint((&mut out[152..232]).try_into().unwrap());
        }
        if let Some(stamp) = self.manifest {
            stamp.encode_checkpoint((&mut out[232..312]).try_into().unwrap());
        }
        checksum(out);
    }
}
