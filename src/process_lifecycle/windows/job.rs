use super::*;
pub(super) fn create(name: &str) -> Result<Handle, String> {
    let name_wide = wide(OsStr::new(name))?;
    let security = owner_security()?;
    let sa = security.attributes();
    unsafe {
        SetLastError(0);
    }
    let raw_job = unsafe { CreateJobObjectW(&sa, name_wide.as_ptr()) };
    let creation_error = unsafe { GetLastError() };
    let job = Handle::checked(raw_job)?;
    if creation_error == ERROR_ALREADY_EXISTS {
        return Err("Windows containment job already exists".into());
    }
    protect(&job)?;
    Ok(job)
}
fn protect(job: &Handle) -> Result<(), String> {
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    if unsafe {
        SetInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    } == 0
    {
        return Err(last("job kill-on-close"));
    }
    Ok(())
}
