use super::*;
use status::*;
impl PlatformService {
    fn manager_name(&self) -> &'static str {
        match self {
            Self::Launchd { .. } => "launchd",
            Self::Systemd { .. } => "systemd",
            Self::TaskScheduler { .. } => "task_scheduler",
        }
    }

    pub(in crate::adapters::mcp::daemon) fn inspect(&self) -> PlatformServiceStatus {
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
}
