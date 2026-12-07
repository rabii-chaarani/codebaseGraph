use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::verify::matches as seal_matches;

pub(super) fn valid(bytes: &[u8; 1024]) -> bool {
    &bytes[..8] == b"CGLEGF01"
        && bytes[8..16] == 1u64.to_le_bytes()
        && padding(bytes)
        && bytes[352..384].iter().any(|value| *value != 0)
        && bytes[688..720].iter().any(|value| *value != 0)
        && seal_matches(bytes)
}

fn padding(bytes: &[u8; 1024]) -> bool {
    bytes[720] <= 1
        && (bytes[720] == 1 || bytes[728..744].iter().all(|value| *value == 0))
        && bytes[18..32]
            .iter()
            .chain(&bytes[721..728])
            .chain(&bytes[744..992])
            .all(|value| *value == 0)
}
