use super::*;
impl FreshLifecycleDirectory {
    pub(super) fn create(path: &Path) -> Result<Self, String> {
        platform::create_private_dir(path)?;
        let identity = crate::storage::locks::path_identity(path).map_err(err)?;
        let directory =
            crate::storage::locks::RootedDirectory::open(path, identity).map_err(err)?;
        Ok(Self {
            path: path.to_owned(),
            directory,
        })
    }
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
    pub(crate) fn directory(&self) -> &crate::storage::locks::RootedDirectory {
        &self.directory
    }
}
impl FreshLifecycleFile {
    pub(crate) fn create(path: &Path) -> Result<Self, String> {
        Ok(Self {
            path: path.to_owned(),
            file: platform::create_private_file(path)?,
        })
    }
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
    pub(crate) fn file(&self) -> &File {
        &self.file
    }
}
