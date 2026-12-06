pub(in crate::storage::maintenance::legacy::stream) mod read;

use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::legacy::stream::protocol::header::geometry::HEADER_BYTES,
    crate::storage::maintenance::legacy::stream::protocol::header::record::LegacyStreamHeader,
};
use {
    crate::storage::maintenance::legacy::stream::protocol::wire::checksum::finish,
    crate::storage::maintenance::legacy::stream::protocol::wire::integer::put,
};

impl LegacyStreamHeader {
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, FixedControlError> {
        let state = read::state(bytes)?;
        Ok(Self {
            cursor: bytes[16..1121].try_into().unwrap(),
            state,
        })
    }

    // The original cursor bytes are retained so reset can restore them exactly.
    pub(crate) fn encode(&self, out: &mut [u8; HEADER_BYTES]) {
        let state = &self.state;
        out.fill(0);
        out[..8].copy_from_slice(b"CGLEG001");
        out[8] = state.identity.kind as u8;
        out[9] = state.intent.phase as u8;
        out[16..1121].copy_from_slice(&self.cursor);
        state
            .identity
            .source
            .encode((&mut out[1128..1640]).try_into().unwrap());
        out[1640..1672].copy_from_slice(&state.identity.context);
        for (offset, value) in [
            (1672, state.extent.physical.offset),
            (1680, state.extent.committed.offset),
            (1688, state.extent.physical.sequence),
            (1696, state.extent.committed.sequence),
            (1768, state.checkpoint.offset),
            (1776, state.checkpoint.len),
            (1792, state.intent.frame.len),
        ] {
            put(&mut out[offset..], value);
        }
        out[1704..1736].copy_from_slice(&state.extent.physical.digest);
        out[1736..1768].copy_from_slice(&state.extent.committed.digest);
        out[1784] = state.intent.frame.kind.byte();
        out[1800..1832].copy_from_slice(&state.intent.frame.digest);
        out[1832..1864].copy_from_slice(&state.checkpoint.ack);
        finish(out);
    }
}
