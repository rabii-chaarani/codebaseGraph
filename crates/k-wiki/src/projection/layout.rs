use super::*;
impl ProjectionStore {
    pub fn new(repository_root: impl Into<PathBuf>) -> Self {
        Self {
            repository_root: repository_root.into(),
            runtime: Arc::new(Mutex::new(StoreRuntime::default())),
        }
    }

    pub fn state_root(&self) -> PathBuf {
        self.repository_root.join(STATE_ROOT_DIR)
    }

    pub fn initialize(&self) -> Result<(), ProjectionStoreError> {
        self.ensure_layout()
    }

    pub fn load_manifest(&self) -> Result<Option<ProjectionManifest>, ProjectionStoreError> {
        read_json_if_exists(self.state_root().join(MANIFEST_FILE))
    }

    pub fn load_current_generation(
        &self,
    ) -> Result<Option<GenerationPointer>, ProjectionStoreError> {
        read_json_if_exists(self.state_root().join(CURRENT_FILE))
    }

    pub(super) fn ensure_layout(&self) -> Result<(), ProjectionStoreError> {
        fs::create_dir_all(self.state_root().join(STAGING_DIR))?;
        fs::create_dir_all(self.state_root().join(GENERATIONS_DIR))?;
        fs::create_dir_all(self.state_root().join(CACHE_DIR))?;
        fs::create_dir_all(self.state_root().join(SITE_DIR))?;
        Ok(())
    }
}
