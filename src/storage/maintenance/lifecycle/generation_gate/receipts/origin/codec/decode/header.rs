use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::format::ORIGIN_BYTES;
use crate::storage::maintenance::lifecycle::generation_gate::wire::field::field;
use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::verify::matches as seal_matches;

pub(super) fn valid(bytes: &[u8; ORIGIN_BYTES]) -> bool {
    &bytes[..8] == b"CGGEN001"
        && u64::from_le_bytes(field(bytes, 8)) == 2
        && padding(bytes)
        && bytes[224..256].iter().any(|value| *value != 0)
        && bytes[320..352].iter().any(|value| *value != 0)
        && seal_matches(bytes)
}

fn padding(bytes: &[u8; ORIGIN_BYTES]) -> bool {
    bytes[1760] <= 1
        && (bytes[1760] == 1 || bytes[1768..1784].iter().all(|value| *value == 0))
        && bytes[17..32]
            .iter()
            .chain(&bytes[1761..1768])
            .chain(&bytes[1784..2016])
            .all(|value| *value == 0)
}
