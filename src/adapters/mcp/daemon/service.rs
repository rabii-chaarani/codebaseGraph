pub(super) mod commands;
pub(super) mod render;
pub(super) mod status;

use self::commands::{
    command_failure, require_executable, run_checked, run_output_bounded, service_not_loaded,
};
use self::render::{render_launchd, render_systemd, render_task_scheduler};
use self::status::{
    inspect_launchd, inspect_systemd, inspect_task_scheduler, PlatformServiceStatus,
};
use super::config::McpDaemonSpec;
use super::STOP_TIMEOUT;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(super) enum PlatformService {
    Launchd { spec: McpDaemonSpec, path: PathBuf },
    Systemd { spec: McpDaemonSpec, path: PathBuf },
    TaskScheduler { spec: McpDaemonSpec, path: PathBuf },
}

impl PlatformService {
    pub(super) fn for_spec(spec: &McpDaemonSpec) -> Result<Self, String> {
        #[cfg(target_os = "macos")]
        {
            let path = home_dir()
                .join("Library/LaunchAgents")
                .join(format!("{}.plist", spec.service_id));
            return Ok(Self::Launchd {
                spec: spec.clone(),
                path,
            });
        }
        #[cfg(target_os = "linux")]
        {
            let path = home_dir()
                .join(".config/systemd/user")
                .join(format!("{}.service", spec.service_id));
            return Ok(Self::Systemd {
                spec: spec.clone(),
                path,
            });
        }
        #[cfg(windows)]
        {
            let path = spec.state_dir.join("mcp-daemon-task.xml");
            return Ok(Self::TaskScheduler {
                spec: spec.clone(),
                path,
            });
        }
        #[allow(unreachable_code)]
        Err("managed MCP daemon services are unsupported on this platform".to_string())
    }

    pub(super) fn manifest_path(&self) -> &Path {
        match self {
            Self::Launchd { path, .. }
            | Self::Systemd { path, .. }
            | Self::TaskScheduler { path, .. } => path,
        }
    }

    fn render(&self) -> String {
        match self {
            Self::Launchd { spec, .. } => render_launchd(spec),
            Self::Systemd { spec, .. } => render_systemd(spec),
            Self::TaskScheduler { spec, .. } => render_task_scheduler(spec),
        }
    }

    fn manager_name(&self) -> &'static str {
        match self {
            Self::Launchd { .. } => "launchd",
            Self::Systemd { .. } => "systemd",
            Self::TaskScheduler { .. } => "task_scheduler",
        }
    }

    fn manifest_current(&self) -> bool {
        fs::read_to_string(self.manifest_path()).is_ok_and(|current| current == self.render())
    }

    pub(super) fn inspect(&self) -> PlatformServiceStatus {
        let manifest_present = self.manifest_path().exists();
        let mut status = PlatformServiceStatus::new(
            self.manager_name(),
            manifest_present,
            self.manifest_current(),
        );
        match self {
            Self::Launchd { spec, .. } => inspect_launchd(spec, &mut status),
            Self::Systemd { spec, .. } => inspect_systemd(spec, &mut status),
            Self::TaskScheduler { spec, .. } => inspect_task_scheduler(spec, &mut status),
        }
        status
    }

    pub(super) fn install_and_start(&self) -> Result<(), String> {
        let manager = match self {
            Self::Launchd { .. } => require_executable("launchctl")?,
            Self::Systemd { .. } => require_executable("systemctl")?,
            Self::TaskScheduler { .. } => require_executable("schtasks.exe")?,
        };
        let path = self.manifest_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                format!(
                    "failed to create service directory {}: {error}",
                    parent.display()
                )
            })?;
        }
        fs::write(path, self.render()).map_err(|error| {
            format!(
                "failed to write service manifest {}: {error}",
                path.display()
            )
        })?;
        match self {
            Self::Launchd { spec, path } => {
                let domain = format!("gui/{}", effective_user_id());
                let _ = run_output_bounded(
                    &manager,
                    &["bootout", &format!("{domain}/{}", spec.service_id)],
                    STOP_TIMEOUT,
                );
                run_checked(&manager, &["bootstrap", &domain, &path.to_string_lossy()])?;
                run_checked(
                    &manager,
                    &["kickstart", "-k", &format!("{domain}/{}", spec.service_id)],
                )
            }
            Self::Systemd { spec, .. } => {
                run_checked(&manager, &["--user", "daemon-reload"])?;
                run_checked(
                    &manager,
                    &[
                        "--user",
                        "enable",
                        "--now",
                        &format!("{}.service", spec.service_id),
                    ],
                )
            }
            Self::TaskScheduler { spec, path } => {
                run_checked(
                    &manager,
                    &[
                        "/Create",
                        "/TN",
                        &spec.service_id,
                        "/XML",
                        &path.to_string_lossy(),
                        "/F",
                    ],
                )?;
                run_checked(&manager, &["/Run", "/TN", &spec.service_id])
            }
        }
    }

    pub(super) fn stop(&self, remove: bool) -> Result<(), String> {
        match self {
            Self::Launchd { spec, path } => {
                let launchctl = require_executable("launchctl")?;
                let target = format!("gui/{}/{}", effective_user_id(), spec.service_id);
                let output = run_output_bounded(&launchctl, &["bootout", &target], STOP_TIMEOUT)?;
                if !output.status.success() && path.exists() && !service_not_loaded(&output) {
                    return Err(command_failure(&launchctl, &output));
                }
            }
            Self::Systemd { spec, .. } => {
                let systemctl = require_executable("systemctl")?;
                let unit = format!("{}.service", spec.service_id);
                let output =
                    run_output_bounded(&systemctl, &["--user", "stop", &unit], STOP_TIMEOUT)?;
                if !output.status.success() && self.manifest_path().exists() {
                    return Err(command_failure(&systemctl, &output));
                }
                if remove {
                    let _ =
                        run_output_bounded(&systemctl, &["--user", "disable", &unit], STOP_TIMEOUT);
                    let _ =
                        run_output_bounded(&systemctl, &["--user", "daemon-reload"], STOP_TIMEOUT);
                }
            }
            Self::TaskScheduler { spec, .. } => {
                let schtasks = require_executable("schtasks.exe")?;
                let _ =
                    run_output_bounded(&schtasks, &["/End", "/TN", &spec.service_id], STOP_TIMEOUT);
                if remove {
                    let output = run_output_bounded(
                        &schtasks,
                        &["/Delete", "/TN", &spec.service_id, "/F"],
                        STOP_TIMEOUT,
                    )?;
                    if !output.status.success()
                        && self.manifest_path().exists()
                        && !service_not_loaded(&output)
                    {
                        return Err(command_failure(&schtasks, &output));
                    }
                }
            }
        }
        if remove {
            let _ = fs::remove_file(self.manifest_path());
        }
        Ok(())
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(unix)]
fn effective_user_id() -> u32 {
    unsafe { libc::geteuid() }
}

#[cfg(not(unix))]
fn effective_user_id() -> u32 {
    0
}
