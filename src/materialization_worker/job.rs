use super::*;

pub(super) struct Job {
    pub workspace: PathBuf,
    pub owner: Option<WorkerWorkspaceOwner>,
    pub state_path: PathBuf,
    pub before_publication: Option<String>,
    pub build_id: String,
}
