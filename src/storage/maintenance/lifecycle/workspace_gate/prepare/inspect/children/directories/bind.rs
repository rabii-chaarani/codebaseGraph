use crate::storage::locks::{FileIdentity, FixedControlError};

use super::super::super::super::super::errors::fixed_invalid;
use super::Intent;

pub(super) fn verify(
    intent: &mut Intent,
    index: usize,
    id: FileIdentity,
    nonce: Option<[u8; 32]>,
) -> Result<(), FixedControlError> {
    let spec = &mut intent.spec;
    if let Some(scope) = intent.terminal {
        let wanted = scope.directories[index - 13].ok_or_else(fixed_invalid)?;
        if (id, nonce) != (wanted.0, Some(wanted.1)) {
            return Err(fixed_invalid());
        }
        spec.present |= 1 << index;
        spec.entries[index] = id;
    } else if spec.present & (1 << index) == 0
        || spec.entries[index] != id
        || nonce != Some(spec.directory_nonces[index - 13])
    {
        return Err(fixed_invalid());
    }
    Ok(())
}
