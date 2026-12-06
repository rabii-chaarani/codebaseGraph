use super::{NativeError, WorkspaceCompletedOutput};
use crate::storage::locks::{created_file_nonce, file_identity};

pub(super) fn matches(output: &WorkspaceCompletedOutput) -> Result<bool, NativeError> {
    let binding = output.binding;
    Ok(file_identity(&output.file)? == binding.output
        && file_identity(
            &output
                .parent
                .open_readonly_file(&binding.name[..binding.name_len as usize])?,
        )? == binding.output
        && output.file.metadata()?.len() == output.len
        && created_file_nonce(&output.file)? == Some(binding.operation))
}
