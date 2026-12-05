mod accounting;

use super::{job_name::terminated_job_name, windows_job_name};
use crate::storage::containment::{BuildDescriptorV2, ContainmentProof};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, ERROR_FILE_NOT_FOUND},
    System::{JobObjects::OpenJobObjectW, SystemServices::JOB_OBJECT_QUERY},
};

pub(crate) fn probe_descriptor(descriptor: &BuildDescriptorV2) -> Result<bool, String> {
    let expected = windows_job_name(descriptor)?;
    if !matches!(&descriptor.proof, ContainmentProof::WindowsJob { name } if name == &expected) {
        return Ok(false);
    }
    let name = terminated_job_name(&expected);
    // The terminated name is live for this call. Access is limited to queries.
    let handle = unsafe { OpenJobObjectW(JOB_OBJECT_QUERY, 0, name.as_ptr()) };
    if handle.is_null() {
        return Ok(unsafe { GetLastError() } == ERROR_FILE_NOT_FOUND);
    }
    let is_empty = accounting::job_is_empty(handle);
    // This call owns the opened handle even if the query fails.
    unsafe { CloseHandle(handle) };
    Ok(is_empty)
}
