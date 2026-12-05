use std::io::ErrorKind;

use crate::storage::locks::{created_file_nonce, FixedControlError, RootedDirectory};

use super::super::super::super::directory::empty;
use super::super::super::super::errors::fixed_invalid;
use super::Intent;

mod bind;

pub(super) fn observe(
    root: &RootedDirectory,
    intent: &mut Intent,
    bytes: &mut [u8; 4096],
    index: usize,
    name: &[u8],
) -> Result<bool, FixedControlError> {
    let child = match root.open_directory_readonly(name) {
        Ok(child) => child,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return missing(intent, index);
        }
        Err(error) => return Err(error.into()),
    };
    bind::verify(
        intent,
        index,
        child.identity(),
        created_file_nonce(&child.pin_handle()?)?,
    )?;
    empty(&child, bytes)?;
    Ok(true)
}

fn missing(intent: &Intent, index: usize) -> Result<bool, FixedControlError> {
    if intent
        .terminal
        .is_some_and(|scope| scope.directories[index - 13].is_some())
    {
        return Err(fixed_invalid());
    }
    Ok(false)
}
