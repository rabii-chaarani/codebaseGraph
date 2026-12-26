use super::*;
impl AgentHooksOptions {
    pub(super) fn paths(&self) -> Result<(PathBuf, PathBuf), String> {
        let config = self
            .config
            .clone()
            .or_else(|| {
                self.repo_root
                    .as_ref()
                    .map(|root| root.join(".codebaseGraph/config.json"))
            })
            .unwrap_or_else(|| PathBuf::from(".codebaseGraph/config.json"));
        let config = absolutize(config);
        let root = self
            .repo_root
            .clone()
            .or_else(|| {
                config
                    .parent()
                    .and_then(|parent| parent.parent())
                    .map(PathBuf::from)
            })
            .unwrap_or(env::current_dir().map_err(|error| error.to_string())?);
        Ok((absolutize(root), config))
    }
}
fn absolutize(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        env::current_dir()
            .map(|cwd| cwd.join(&path))
            .unwrap_or_else(|_| path)
    }
}
