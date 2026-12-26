use super::*;
pub(super) fn suspended(
    application: &[u16],
    command: &mut [u16],
    env: &mut [u16],
    startup: &STARTUPINFOEXW,
) -> Result<PROCESS_INFORMATION, String> {
    let mut pi: PROCESS_INFORMATION = unsafe { zeroed() };
    // JOB_LIST contains the process from its first instruction; suspension is only
    // the START gate, never an interval before assignment to containment.
    if unsafe {
        CreateProcessW(
            application.as_ptr(),
            command.as_mut_ptr(),
            null(),
            null(),
            1,
            EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT | CREATE_SUSPENDED,
            env.as_mut_ptr().cast(),
            null(),
            &startup.StartupInfo,
            &mut pi,
        )
    } == 0
    {
        return Err(last("create contained process"));
    }
    Ok(pi)
}
