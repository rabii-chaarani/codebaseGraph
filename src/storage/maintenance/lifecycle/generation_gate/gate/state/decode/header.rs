use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::verify::matches as seal_matches;

pub(super) fn valid(b: &[u8]) -> bool {
    b.len() == 256
        && &b[..8] == b"CGGRMV01"
        && b[10..16].iter().all(|value| *value == 0)
        && seal_matches(b)
}
