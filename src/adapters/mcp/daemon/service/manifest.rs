use super::*;
use render::*;
use std::fs;
impl PlatformService {
    pub(in crate::adapters::mcp::daemon::service) fn render(&self) -> String {
        match self {
            Self::Launchd { spec, .. } => render_launchd(spec),
            Self::Systemd { spec, .. } => render_systemd(spec),
            Self::TaskScheduler { spec, .. } => render_task_scheduler(spec),
        }
    }

    pub(in crate::adapters::mcp::daemon::service) fn manifest_current(&self) -> bool {
        fs::read_to_string(self.manifest_path()).is_ok_and(|current| current == self.render())
    }

    pub(in crate::adapters::mcp::daemon::service) fn write_manifest(&self) -> Result<(), String> {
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
        Ok(())
    }
}
