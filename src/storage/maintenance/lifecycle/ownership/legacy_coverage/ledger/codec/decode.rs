use super::super::Problem;
use super::{get, Digest, Ledger, Sha256, BYTES, COUNT};
use crate::storage::locks::FixedControlError as Error;
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger::identity::LedgerBinding;

impl Ledger {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn decode(
        b: &[u8; BYTES],
    ) -> Result<Self, Error> {
        if &b[..8] != b"CGLCOV01"
            || b[8] as usize > COUNT
            || b[9..16].iter().chain(&b[496..BYTES - 32]).any(|x| *x != 0)
            || Sha256::digest(&b[..BYTES - 32]).as_slice() != &b[BYTES - 32..]
        {
            return Err(Problem::Changed.into());
        }
        Ok(Self {
            binding: LedgerBinding {
                managed: get(&b[16..32]),
                artifact: get(&b[32..48]),
                writer: get(&b[48..64]),
                coordination: get(&b[64..80]),
                nonce: b[80..112].try_into().unwrap(),
                scope: b[144..176].try_into().unwrap(),
            },
            operation: b[112..144].try_into().unwrap(),
            index: b[8] as usize,
            ids: std::array::from_fn(|i| get(&b[176 + i * 16..192 + i * 16])),
        })
    }
}
