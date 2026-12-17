use super::*;
pub(super) fn spawn(
    spec: &SpawnSpec,
    job: &Handle,
    name: &str,
) -> Result<PROCESS_INFORMATION, String> {
    let stdin = File::open("NUL").map_err(err)?;
    let stderr = open_private_append(&spec.stderr_path)?;
    let stdin = duplicate(stdin.as_raw_handle())?;
    let stdout = duplicate(std::io::stdout().as_raw_handle())?;
    let stderr = duplicate(stderr.as_raw_handle())?;
    let mut handles = [stdin.0, stdout.0, stderr.0];
    let mut jobs = [job.0];

    let mut attributes = list::build(&mut handles, &mut jobs)?;
    let application = wide(spec.program.as_os_str())?;
    let mut command = command::command_line(spec)?;
    let mut env = environment(name)?;
    let mut startup: STARTUPINFOEXW = unsafe { zeroed() };
    startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    startup.StartupInfo.hStdInput = stdin.0;
    startup.StartupInfo.hStdOutput = stdout.0;
    startup.StartupInfo.hStdError = stderr.0;
    startup.lpAttributeList = attributes.ptr();
    create::suspended(&application, &mut command, &mut env, &startup)
}
