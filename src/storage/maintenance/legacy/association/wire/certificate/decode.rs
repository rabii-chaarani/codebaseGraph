use super::{LegacyCacheCertificate, LegacyIssue, LEGACY_CERTIFICATE_BYTES};
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::legacy::association::{fixed, wire::integer::get_u64};

mod header;
mod rows;

impl LegacyCacheCertificate {
    pub(crate) fn decode(bytes: &[u8; LEGACY_CERTIFICATE_BYTES]) -> Result<Self, LegacyIssue> {
        let logical_len = header::verify(bytes)?;
        let stamp = FixedFileStamp::decode_checkpoint((&bytes[48..128]).try_into().unwrap())
            .map_err(fixed)?;
        let rows = get_u64(&bytes[640..]);
        let facts = rows::read(bytes, rows, logical_len.unwrap_or(stamp.len()))?;
        Ok(Self {
            logical_len,
            key: bytes[16..48].try_into().unwrap(),
            stamp,
            digest: bytes[128..160].try_into().unwrap(),
            facts,
            rows,
            loader_usable: bytes[8] == 1,
        })
    }
}
