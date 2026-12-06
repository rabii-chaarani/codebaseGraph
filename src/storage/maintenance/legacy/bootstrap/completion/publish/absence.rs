use super::super::LegacyCompletionAuthority;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use std::fs::File;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::STATE,
};

pub(super) fn open_state(
    authority: &LegacyCompletionAuthority<'_>,
    binding: &Binding,
) -> Result<File, FixedControlError> {
    require(authority, binding)?;
    authority
        .directory()
        .open_existing(STATE)
        .map_err(FixedControlError::from)
}

fn require(
    authority: &LegacyCompletionAuthority<'_>,
    binding: &Binding,
) -> Result<(), FixedControlError> {
    if binding.kind == LegacyScopeKind::ManagedGeneration {
        absent(
            authority
                .member_parent()
                .open_directory_readonly(authority.member_name()),
        )
    } else {
        absent(
            authority
                .directory()
                .open_readonly_file(&binding.database[..binding.database_len]),
        )?;
        absent(authority.directory().open_readonly_file(b"manifest.json"))
    }
}

fn absent<T>(result: std::io::Result<T>) -> Result<(), FixedControlError> {
    match result {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
        Ok(_) => Err(invalid(Problem::Changed)),
    }
}
