use super::{RootedDirectory, StagingIssue, StagingPayloadCertificate};

pub(super) fn still_present(
    root: &RootedDirectory,
    certificate: &StagingPayloadCertificate,
) -> Result<bool, StagingIssue> {
    let address = certificate.witness_address();
    let name = &address.name[..usize::from(address.name_len)];
    match root.open_readonly_file(name) {
        Ok(file) => address
            .stamp
            .recheck(&file)
            .map(|()| true)
            .map_err(|_| StagingIssue::Changed),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}
