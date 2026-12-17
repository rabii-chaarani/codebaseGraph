//! Windows 10+ containment, atomically assigned at process creation.
use super::*;
use std::{
    ffi::{OsStr, OsString},
    mem::{size_of, size_of_val, zeroed},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle},
        process::ExitStatusExt,
    },
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{
        Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW, SECURITY_ATTRIBUTES,
    },
    Storage::FileSystem::{CreateDirectoryW, CreateFileW, CREATE_NEW, FILE_ATTRIBUTE_NORMAL},
    System::{JobObjects::*, Threading::*},
};

use windows_sys::Win32::System::SystemServices::JOB_OBJECT_QUERY;

const CONTEXT: &str = "CODEBASE_GRAPH_WINDOWS_JOB_V2";
struct Handle(HANDLE);
struct SecurityDescriptor(*mut core::ffi::c_void);
struct Attributes {
    storage: Vec<usize>,
    initialized: bool,
}
fn last(operation: &str) -> String {
    format!("{operation}: {}", std::io::Error::last_os_error())
}
fn job_name(d: &BuildDescriptorV2) -> Result<String, String> {
    crate::storage::containment::windows_job_name(d)
}

mod attributes;
mod encoding;
mod environment;
mod filesystem;
mod handle;
mod private;
mod security;
use encoding::{quote, wide};
use environment::environment;
use filesystem::filesystem_path;
use handle::duplicate;
pub(super) use private::{create_private_dir, create_private_file};
use security::owner_security;
fn active(job: HANDLE) -> Result<u32, String> {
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
fn await_empty(job: HANDLE, deadline: Instant) -> Result<(), String> {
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

pub(super) struct Contained {
    job: Handle,
    process: Handle,
    thread: Option<Handle>,
    pid: u32,
    teardown_attempted: bool,
}
impl Contained {
    pub fn spawn(spec: &SpawnSpec, descriptor: &mut BuildDescriptorV2) -> Result<Self, String> {
        let name = job_name(descriptor)?;
        let name_wide = wide(OsStr::new(&name))?;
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
        descriptor.proof = ContainmentProof::WindowsJob { name: name.clone() };
        // Recovery must know the job identity before any contained child exists.
        write_json(&descriptor.lifecycle_dir.join("proof.json"), descriptor)?;
        let stdin = File::open("NUL").map_err(err)?;
        let stderr = open_private_append(&spec.stderr_path)?;
        let stdin = duplicate(stdin.as_raw_handle())?;
        let stdout = duplicate(std::io::stdout().as_raw_handle())?;
        let stderr = duplicate(stderr.as_raw_handle())?;
        let mut handles = [stdin.0, stdout.0, stderr.0];
        let mut jobs = [job.0];
        let mut attributes = Attributes::new()?;
        attributes.set(
            PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
            handles.as_mut_ptr().cast(),
            size_of_val(&handles),
        )?;
        attributes.set(
            PROC_THREAD_ATTRIBUTE_JOB_LIST,
            jobs.as_mut_ptr().cast(),
            size_of_val(&jobs),
        )?;
        let application = wide(spec.program.as_os_str())?;
        let mut command = quote(spec.program.as_os_str())?;
        for arg in &spec.args {
            command.push(b' ' as u16);
            command.extend(quote(arg)?);
        }
        command.push(0);
        let mut env = environment(&name)?;
        let mut startup: STARTUPINFOEXW = unsafe { zeroed() };
        startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = stdin.0;
        startup.StartupInfo.hStdOutput = stdout.0;
        startup.StartupInfo.hStdError = stderr.0;
        startup.lpAttributeList = attributes.ptr();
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
        let contained = Self {
            job,
            process: Handle(pi.hProcess),
            thread: Some(Handle(pi.hThread)),
            pid: pi.dwProcessId,
            teardown_attempted: false,
        };
        let mut member = 0;
        if unsafe { IsProcessInJob(contained.process.0, contained.job.0, &mut member) } == 0 {
            return Err(last("verify contained process membership"));
        }
        if member == 0 {
            return Err("created process is not in its containment job".into());
        }
        Ok(contained)
    }
    pub fn id(&self) -> u32 {
        self.pid
    }
    pub fn start(&mut self) -> Result<(), String> {
        if let Some(thread) = self.thread.as_ref() {
            let previous = unsafe { ResumeThread(thread.0) };
            if previous == u32::MAX {
                return Err(last("start contained process"));
            }
            if previous != 1 {
                return Err(format!(
                    "unexpected Windows start-gate suspension count: {previous}"
                ));
            }
        }
        self.thread.take();
        Ok(())
    }
    pub fn exited(&mut self) -> Result<bool, String> {
        match unsafe { WaitForSingleObject(self.process.0, 0) } {
            WAIT_OBJECT_0 => Ok(true),
            WAIT_TIMEOUT => Ok(false),
            _ => Err(last("wait contained process")),
        }
    }
    pub fn teardown(&mut self, deadline: Instant) -> Result<std::process::ExitStatus, String> {
        self.teardown_attempted = true;
        if active(self.job.0)? > 0 && unsafe { TerminateJobObject(self.job.0, 1) } == 0 {
            return Err(last("terminate Windows job"));
        }
        await_empty(self.job.0, deadline)?;
        let remaining = deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(u32::MAX as u128 - 1) as u32;
        if unsafe { WaitForSingleObject(self.process.0, remaining) } != WAIT_OBJECT_0 {
            return Err(last("wait contained exit"));
        }
        let mut code = 0;
        if unsafe { GetExitCodeProcess(self.process.0, &mut code) } == 0 {
            return Err(last("contained exit code"));
        }
        Ok(std::process::ExitStatus::from_raw(code))
    }
}
impl Drop for Contained {
    fn drop(&mut self) {
        if !self.teardown_attempted {
            let _ = self.teardown(Instant::now() + DEADLINE);
        }
    }
}

pub(super) fn recover_empty(descriptor: &BuildDescriptorV2) -> Result<bool, String> {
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
pub(super) fn validate_inherited() -> Result<bool, String> {
    let Some(name) = std::env::var_os(CONTEXT) else {
        return Ok(false);
    };
    let Some(name) = name.to_str() else {
        return Err("invalid inherited job context".into());
    };
    let Some(identity) = name.strip_prefix("Global\\codebase-graph-v2-") else {
        return Err("invalid inherited job context".into());
    };
    if identity.len() != 64 || !identity.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid inherited job context".into());
    }
    let mut member = 0;
    if unsafe { IsProcessInJob(GetCurrentProcess(), null_mut(), &mut member) } == 0 {
        return Err(last("inherited job membership"));
    }
    if member == 0 {
        return Err("inherited Windows job membership is absent".into());
    }
    // NULL queries our assigned job; opening a named handle here would keep it alive.
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
    if unsafe {
        QueryInformationJobObject(
            null_mut(),
            JobObjectExtendedLimitInformation,
            (&mut limits as *mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            null_mut(),
        )
    } == 0
    {
        return Err(last("inherited job limits"));
    }
    let flags = limits.BasicLimitInformation.LimitFlags;
    if flags & JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE != 0
        && flags & (JOB_OBJECT_LIMIT_BREAKAWAY_OK | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK) == 0
    {
        Ok(true)
    } else {
        Err("inherited Windows job limits do not enforce containment".into())
    }
}
pub(super) fn configure_inherited_command(_command: &mut Command) -> Result<(), String> {
    if validate_inherited()? {
        Ok(())
    } else {
        Err("protected phase requires Windows v2 containment".into())
    }
}
pub(super) fn run_exec(_path: &Path) -> Result<(), String> {
    Err(
        "contained-exec-v2 is Unix-only; Windows guardians create the target directly in its job"
            .into(),
    )
}

#[cfg(test)]
mod tests;
