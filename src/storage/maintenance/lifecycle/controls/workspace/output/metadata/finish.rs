use super::{
    FreshLifecycleFile, WorkspaceControlFile, WorkspaceControlPublication, WorkspaceCreatedControl,
};
use std::io;
use std::path::Path;

mod namespace;
mod publish;

impl WorkspaceControlFile {
    pub(crate) fn publish_recorded(
        self,
        path: &Path,
    ) -> io::Result<Option<WorkspaceControlPublication>> {
        self.finish_control(Some(path))
    }

    pub(crate) fn finish_created(self) -> io::Result<()> {
        self.finish_created_recorded().map(|_| ())
    }

    pub(crate) fn finish_created_recorded(self) -> io::Result<Option<WorkspaceControlPublication>> {
        self.finish_control(None)
    }

    fn finish_control(
        self,
        destination: Option<&Path>,
    ) -> io::Result<Option<WorkspaceControlPublication>> {
        match self {
            Self::Plain(fresh) => {
                fresh.file().sync_all()?;
                publish::rename(fresh, destination)?;
                Ok(None)
            }
            Self::Tracked(control) => publish::tracked(control, destination),
        }
    }
}
