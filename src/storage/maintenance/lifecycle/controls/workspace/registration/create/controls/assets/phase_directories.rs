use super::{
    invalid_control_io, set_created_file_nonce, NativeError, RootedDirectory,
    WorkspaceDirectoryIncarnation,
};

pub(super) fn create(
    root: &RootedDirectory,
) -> Result<[WorkspaceDirectoryIncarnation; 2], NativeError> {
    let staging = root.create_directory(b"staging")?;
    let candidate = root.create_directory(b"candidate")?;
    let mut staging_nonce = [0; 32];
    let mut candidate_nonce = [0; 32];
    getrandom::fill(&mut staging_nonce).map_err(|_| invalid_control_io())?;
    getrandom::fill(&mut candidate_nonce).map_err(|_| invalid_control_io())?;
    set_created_file_nonce(&staging.pin_handle()?, &staging_nonce)?;
    set_created_file_nonce(&candidate.pin_handle()?, &candidate_nonce)?;
    Ok([
        WorkspaceDirectoryIncarnation {
            identity: staging.identity(),
            nonce: staging_nonce,
        },
        WorkspaceDirectoryIncarnation {
            identity: candidate.identity(),
            nonce: candidate_nonce,
        },
    ])
}
