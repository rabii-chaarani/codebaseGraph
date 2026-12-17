use super::*;
impl PlatformService {
    pub(in crate::adapters::mcp::daemon) fn program(&self) -> &'static str {
        match self {
            Self::Launchd { .. } => "launchctl",
            Self::Systemd { .. } => "systemctl",
            Self::TaskScheduler { .. } => "schtasks.exe",
        }
    }
    pub(in crate::adapters::mcp::daemon) fn install_and_start(&self) -> Result<(), String> {
        let manager = commands::require_executable(self.program())?;
        self.write_manifest()?;
        match self {
            Self::Launchd { spec, path } => launchd::install(&manager, spec, path),
            Self::Systemd { spec, .. } => systemd::install(&manager, spec),
            Self::TaskScheduler { spec, path } => scheduler::install(&manager, spec, path),
        }
    }
}
