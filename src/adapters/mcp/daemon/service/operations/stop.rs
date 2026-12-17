use super::*;
impl PlatformService {
    pub(in crate::adapters::mcp::daemon) fn stop(&self, remove: bool) -> Result<(), String> {
        match self {
            Self::Launchd { spec, path } => launchd::stop(spec, path)?,
            Self::Systemd { spec, path } => systemd::stop(spec, path, remove)?,
            Self::TaskScheduler { spec, path } => scheduler::stop(spec, path, remove)?,
        }
        if remove {
            let _ = std::fs::remove_file(self.manifest_path());
        }
        Ok(())
    }
}
