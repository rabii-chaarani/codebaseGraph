use crate::storage::locks::{
    FileIdentity, FixedControlError as Error, FixedControlProblem as Problem,
};

use super::super::{identities, MAGIC};

pub(super) fn header(input: &[u8; 512]) -> Result<(), Error> {
    if &input[..8] != MAGIC
        || u32::from_le_bytes(input[8..12].try_into().unwrap()) != 2
        || !matches!(input[12], 1 | 2)
        || input[13..16].iter().any(|b| *b > 1)
        || input[280..].iter().any(|b| *b != 0)
    {
        return Err(Error::Invalid(Problem::InvalidRecord));
    }
    Ok(())
}

pub(super) fn roots(input: &[u8; 512]) -> Result<[Option<FileIdentity>; 2], Error> {
    let mut roots = [None, None];
    for (index, root) in roots.iter_mut().enumerate() {
        if input[14 + index] == 1 {
            *root = Some(identities::read(input, 8 + index));
        } else if identities::record(input, 8 + index).iter().any(|b| *b != 0) {
            return Err(Error::Invalid(Problem::InvalidRecord));
        }
    }
    Ok(roots)
}
