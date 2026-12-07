use super::super::{DIGEST_OFFSET, MAGIC};
use sha2::{Digest, Sha256};

pub(super) fn valid_envelope(input: &[u8; 512]) -> bool {
    &input[..8] == MAGIC
        && input[8..13].iter().all(|flag| *flag <= 1)
        && input[13..16]
            .iter()
            .chain(&input[345..DIGEST_OFFSET])
            .all(|byte| *byte == 0)
        && Sha256::digest(&input[..DIGEST_OFFSET]).as_slice() == &input[DIGEST_OFFSET..]
}
