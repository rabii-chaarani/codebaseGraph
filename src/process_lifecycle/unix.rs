use super::*;
use std::{
    ffi::CString,
    io,
    os::{
        fd::{AsRawFd, BorrowedFd, FromRawFd},
        unix::{
            fs::{FileTypeExt, MetadataExt, OpenOptionsExt},
            process::CommandExt,
        },
    },
    sync::Once,
};
const WATCH_ENV: &str = "CODEBASE_GRAPH_GUARDIAN_WATCH_FD_V2";
const GROUP_ENV: &str = "CODEBASE_GRAPH_GROUP_V2";
const FD_ENV: &str = "CODEBASE_GRAPH_CONTAINMENT_FD_V2";
const PROOF_ENV: &str = "CODEBASE_GRAPH_CONTAINMENT_PROOF_V2";
static WATCHDOG: Once = Once::new();
pub(super) struct Contained {
    child: Child,
    gate: Option<ChildStdin>,
    fifo: File,
    writer: Option<File>,
    proof: BuildDescriptorV2,
    _lifetime_writer: File,
    teardown_attempted: bool,
}
mod fifo;
mod launch;
mod lifetime;
mod spawn;
impl Contained {
    pub fn id(&self) -> u32 {
        self.child.id()
    }
    pub fn start(&mut self) -> Result<(), String> {
        if let Some(mut gate) = self.gate.take() {
            gate.write_all(b"S").map_err(err)?;
        }
        Ok(())
    }
}
mod exit;
mod signal;
mod teardown;
impl Drop for Contained {
    fn drop(&mut self) {
        if !self.teardown_attempted {
            let _ = self.teardown(Instant::now() + DEADLINE);
        }
    }
}
fn fifo_empty(fifo: &mut File) -> Result<bool, String> {
    let mut byte = [0];
    match fifo.read(&mut byte) {
        Ok(0) => Ok(true),
        Ok(_) => Err("containment FIFO unexpectedly contains bytes".into()),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(e) => Err(err(e)),
    }
}
pub(super) fn recover_empty(d: &BuildDescriptorV2) -> Result<bool, String> {
    crate::storage::containment::probe_descriptor(d)
}
fn inherited_proof() -> Result<Option<(i32, Launch)>, String> {
    let Some(raw) = std::env::var_os(FD_ENV) else {
        return Ok(None);
    };
    let fd: i32 = raw
        .to_str()
        .ok_or("invalid containment fd")?
        .parse()
        .map_err(err)?;
    let path = std::env::var_os(PROOF_ENV).ok_or("missing containment proof")?;
    let launch: Launch = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
    let ContainmentProof::UnixFifo { device, inode, .. } = launch.descriptor.proof else {
        return Err("invalid inherited FIFO proof".into());
    };
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 || flags & libc::O_ACCMODE != libc::O_WRONLY {
        return Err("inherited containment fd is not a writer".into());
    }
    let metadata = File::from(
        unsafe { BorrowedFd::borrow_raw(fd) }
            .try_clone_to_owned()
            .map_err(err)?,
    )
    .metadata()
    .map_err(err)?;
    if !metadata.file_type().is_fifo() || metadata.dev() != device || metadata.ino() != inode {
        return Err("inherited containment writer identity mismatch".into());
    }
    Ok(Some((fd, launch)))
}
pub(super) fn validate_inherited() -> Result<bool, String> {
    let Some((_, _launch)) = inherited_proof()? else {
        return Ok(false);
    };
    let watch_fd: i32 = std::env::var(WATCH_ENV)
        .map_err(err)?
        .parse()
        .map_err(err)?;
    let expected_group: i32 = std::env::var(GROUP_ENV)
        .map_err(err)?
        .parse()
        .map_err(err)?;
    if unsafe { libc::getpgrp() } != expected_group {
        return Err("inherited process group mismatch".into());
    }
    let mut stat = std::mem::MaybeUninit::<libc::stat>::zeroed();
    if unsafe { libc::fstat(watch_fd, stat.as_mut_ptr()) } != 0 {
        return Err("guardian lifetime pipe is closed".into());
    }
    WATCHDOG.call_once(move || {
        thread::spawn(move || {
            let mut byte = [0u8];
            loop {
                let result = unsafe { libc::read(watch_fd, byte.as_mut_ptr().cast(), 1) };
                if result < 0 && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                if result <= 0 {
                    if unsafe { libc::getpgrp() } == expected_group {
                        unsafe { libc::kill(-expected_group, libc::SIGKILL) };
                    }
                    break;
                }
            }
        });
    });
    Ok(true)
}
pub(super) fn configure_inherited_command(command: &mut Command) -> Result<(), String> {
    if let Some((fd, _)) = inherited_proof()? {
        let watch_fd: i32 = std::env::var(WATCH_ENV)
            .map_err(err)?
            .parse()
            .map_err(err)?;
        unsafe {
            command.pre_exec(move || {
                if libc::fcntl(fd, libc::F_SETFD, 0) < 0
                    || libc::fcntl(watch_fd, libc::F_SETFD, 0) < 0
                {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    Ok(())
}
pub(super) fn run_exec(path: &Path) -> Result<(), String> {
    let launch: Launch = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
    if inherited_proof()?.is_none() {
        return Err("contained exec has no inherited writer".into());
    }
    if unsafe { libc::getpgrp() } != unsafe { libc::getpid() } {
        return Err("contained exec is not its anchored group leader".into());
    }
    write_json(
        &launch.descriptor.lifecycle_dir.join("inherited.ack"),
        &true,
    )?;
    let mut gate = [0];
    std::io::stdin().read_exact(&mut gate).map_err(err)?;
    if gate != *b"S" {
        return Err("invalid contained START gate".into());
    }
    std::env::set_var(GROUP_ENV, unsafe { libc::getpgrp() }.to_string());
    let mut command = Command::new(&launch.spec.program);
    command.args(&launch.spec.args).stdin(Stdio::null());
    configure_inherited_command(&mut command)?;
    Err(err(command.exec()))
}

pub(super) fn create_private_dir(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::DirBuilderExt;
    let mut builder = fs::DirBuilder::new();
    builder.mode(0o700).create(path).map_err(err)
}
pub(super) fn create_private_file(path: &Path) -> Result<File, String> {
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)
        .map_err(err)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
#[test]
fn lifetime_pipe_has_close_on_exec() {
    let (r, w) = lifetime::pipe().unwrap();
    for f in [r, w] {
        let flags = unsafe { libc::fcntl(f.as_raw_fd(), libc::F_GETFD) };
        assert!(flags >= 0);
        assert_ne!(flags & libc::FD_CLOEXEC, 0);
    }
}

mod ack;
mod private_fifo;

#[cfg(test)]
#[test]
fn exit_requires_terminal_code_and_pid() {
    assert!(!exit::is_exit(0, libc::CLD_EXITED));
    assert!(!exit::is_exit(1, libc::CLD_STOPPED));
    assert!(exit::is_exit(1, libc::CLD_KILLED));
}
