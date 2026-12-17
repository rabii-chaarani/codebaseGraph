use super::*;
pub(super) fn active(job: HANDLE) -> Result<u32, String> {
    let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { zeroed() };
    if unsafe {
        QueryInformationJobObject(
            job,
            JobObjectBasicAccountingInformation,
            (&mut info as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
            size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
            null_mut(),
        )
    } == 0
    {
        return Err(last("containment_unknown: query job membership"));
    }
    Ok(info.ActiveProcesses)
}
pub(super) fn await_empty(job: HANDLE, deadline: Instant) -> Result<(), String> {
    loop {
        if active(job)? == 0 {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("containment_unknown: Windows job still has active processes".into());
        }
        thread::sleep(TICK);
    }
}
