use super::*;
pub(in crate::process_lifecycle) fn recover_empty(
    descriptor: &BuildDescriptorV2,
) -> Result<bool, String> {
    let expected = job_name(descriptor)?;
    match &descriptor.proof {
        ContainmentProof::WindowsJob { name } if *name == expected => {}
        _ => return Err("containment_unknown: Windows job proof mismatch".into()),
    }
    let name = wide(OsStr::new(&expected))?;
    let raw = unsafe { OpenJobObjectW(JOB_OBJECT_QUERY, 0, name.as_ptr()) };
    if raw.is_null() {
        let code = unsafe { GetLastError() };
        return if code == ERROR_FILE_NOT_FOUND {
            Ok(true)
        } else {
            Err(format!(
                "containment_unknown: OpenJobObjectW failed ({code})"
            ))
        };
    }
    let job = Handle(raw);
    // This is evidence collection only. Nonempty jobs must reach the guardian's
    // authenticated CANCEL path; unknown authority preserves their metadata.
    // Drop the temporary query handle promptly so it cannot extend job lifetime.
    active(job.0).map(|count| count == 0)
}
