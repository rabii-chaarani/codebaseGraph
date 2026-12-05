mod read;

use crate::storage::maintenance_legacy_stream::protocol::header::{
    geometry::HEADER_BYTES, record::LegacyStreamHeader,
};
use crate::storage::maintenance_legacy_stream::{
    protocol::wire::checksum::finish, protocol::wire::integer::put,
};

impl LegacyStreamHeader {
    pub(crate) fn encode(&self, out: &mut [u8; HEADER_BYTES]) {
        out.fill(0);
        out[..8].copy_from_slice(b"CGLEG001");
        out[8] = self.identity.kind as u8;
        out[9] = self.intent.phase as u8;
        out[16..1121].copy_from_slice(&self.cursor);
        self.identity
            .source
            .encode((&mut out[1128..1640]).try_into().unwrap());
        out[1640..1672].copy_from_slice(&self.identity.context);
        for (offset, value) in [
            (1672, self.extent.physical.offset),
            (1680, self.extent.committed.offset),
            (1688, self.extent.physical.sequence),
            (1696, self.extent.committed.sequence),
            (1768, self.checkpoint.offset),
            (1776, self.checkpoint.len),
            (1792, self.intent.len),
        ] {
            put(&mut out[offset..], value);
        }
        out[1704..1736].copy_from_slice(&self.extent.physical.digest);
        out[1736..1768].copy_from_slice(&self.extent.committed.digest);
        out[1784] = self.intent.kind.byte();
        out[1800..1832].copy_from_slice(&self.intent.digest);
        out[1832..1864].copy_from_slice(&self.checkpoint.ack);
        finish(out);
    }
}
