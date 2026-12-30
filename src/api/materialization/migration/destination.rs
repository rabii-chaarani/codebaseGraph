use super::*;
use std::io::{Read, Write};

const OWNER: &[u8] = b"syntax-owner";
pub(super) struct Destination {
    pub path: PathBuf,
    repo: RootedDirectory,
    state: RootedDirectory,
    store: RootedDirectory,
}
fn directory(parent: &RootedDirectory, name: &[u8]) -> Result<RootedDirectory> {
    match parent.open_directory(name) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let new = parent.create_directory(name)?;
            parent.sync_namespace()?;
            Ok(new)
        }
        r => Ok(r?),
    }
}
impl Destination {
    pub fn open(root: &Path, path: PathBuf) -> Result<Self> {
        let repo = RootedDirectory::open(root, path_identity(root)?)?;
        let state = directory(&repo, b".codebaseGraph")?;
        let store = match state.open_directory(b"syntax-v6") {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                bootstrap(&state, repo.identity())?
            }
            result => result?,
        };
        let target = Self {
            path,
            repo,
            state,
            store,
        };
        target.validate()?;
        Ok(target)
    }
    pub fn validate(&self) -> Result<()> {
        self.check_directories()?;
        verify(&self.store, self.repo.identity())
    }
    fn check_directories(&self) -> Result<()> {
        let state = self
            .path
            .parent()
            .ok_or_else(|| invalid("missing state parent"))?;
        let root = state
            .parent()
            .ok_or_else(|| invalid("missing repository parent"))?;

        if self.repo.identity() != path_identity(root)?
            || self.state.identity() != path_identity(state)?
            || self.store.identity() != path_identity(&self.path)?
        {
            return Err(invalid("syntax destination changed"));
        }
        Ok(())
    }
}
pub(crate) fn check_receipt(root: &Path, path: &Path) -> Result<()> {
    match path.join("syntax-owner").symlink_metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        other => {
            other?;
        }
    }
    verify(
        &RootedDirectory::open(path, path_identity(path)?)?,
        path_identity(root)?,
    )
}
fn verify(store: &RootedDirectory, repo: FileIdentity) -> Result<()> {
    let mut record = Vec::new();
    store
        .open_readonly_file(OWNER)?
        .take(512)
        .read_to_end(&mut record)?;
    if record != receipt(repo, store.identity())? {
        return Err(invalid(
            "syntax destination changed or is not owned by this repository",
        ));
    }
    Ok(())
}

fn receipt(repo: FileIdentity, store: FileIdentity) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(&("syntax-v6", repo, store))?)
}
fn bootstrap(state: &RootedDirectory, repo: FileIdentity) -> Result<RootedDirectory> {
    use crate::storage::locks::FixedControlKind;
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce).map_err(invalid)?;
    let temp = format!(".syntax-bootstrap-{}", crate::hash::hex_lower(&nonce));
    let staged = state.create_directory(temp.as_bytes())?;
    bind(&staged, repo)?;
    let expected = staged.identity();
    drop(staged);
    state.rename_no_replace(
        temp.as_bytes(),
        state,
        b"syntax-v6",
        expected,
        FixedControlKind::Directory,
    )?;
    state.sync_namespace()?;
    Ok(state.open_directory(b"syntax-v6")?)
}
fn bind(staged: &RootedDirectory, repo: FileIdentity) -> Result<()> {
    let mut file = staged.create_new(OWNER)?;
    file.write_all(&receipt(repo, staged.identity())?)?;
    file.sync_all()?;
    drop(file);
    staged.sync_namespace()?;
    Ok(())
}
