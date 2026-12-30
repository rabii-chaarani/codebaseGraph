use super::*;
use crate::storage::{direct::DirectStore, layout::direct::DirectLayout, managed::GraphStorage};

pub(super) struct Authority {
    _leases: Vec<WriterLease>,
    base: Predecessor,
    parent: FileIdentity,
}

#[derive(PartialEq)]
pub(crate) struct Predecessor {
    managed: Option<Base>,
    direct: Option<Base>,
    interrupted: Option<(FileIdentity, [u8; 32])>,
    prior: Prior,
}
#[derive(PartialEq)]
enum Prior {
    Absent,
    Observed(FileIdentity, std::time::SystemTime, u64),
    Unverified,
}

#[derive(PartialEq)]
struct Base {
    path: PathBuf,
    database: FileIdentity,
    length: u64,
    modified: std::time::SystemTime,
    manifest: [u8; 32],
}
fn parent(owner: &RepositoryIdentity) -> PathBuf {
    owner
        .storage_root
        .clone()
        .unwrap_or_else(|| RepoPaths::derive(&owner.repo_root).state_dir)
}
pub(super) fn acquire(owner: &RepositoryIdentity) -> Result<Authority> {
    owner.validate().map_err(invalid)?;
    Ok(Authority {
        _leases: lock(owner)?,
        base: observe(owner)?,
        parent: path_identity(&parent(owner))?,
    })
}
fn lock(owner: &RepositoryIdentity) -> Result<Vec<WriterLease>> {
    let mut leases = Vec::new();
    if let Some(root) = &owner.storage_root {
        leases.push(GraphStorage::managed(root).syntax_authority()?);
    }
    let (db, manifest) = owner.direct_pair();
    let layout = DirectLayout::new(db, manifest);
    if needs_direct(owner, &layout)? {
        leases.push(DirectStore::new(layout)?.syntax_authority()?);
    }
    Ok(leases)
}
fn needs_direct(owner: &RepositoryIdentity, layout: &DirectLayout) -> Result<bool> {
    let journal = RepoPaths::derive(&owner.repo_root)
        .state_dir
        .join("syntax-v6/publication");
    Ok(owner.storage_root.is_none() || pending(layout)? || present(&journal)?)
}
impl Authority {
    pub(super) fn release_recovery_guards(&mut self) {
        for lease in &mut self._leases {
            lease.release_recovery_guards();
        }
    }
    pub(super) fn writer<'a>(&self, dir: &'a Path, managed: bool) -> Result<Writer<'a>> {
        let writer = Writer::acquire(dir)?;
        if managed && self._leases.len() == 2 {
            writer.recover_direct()?;
        }
        Ok(writer)
    }
    pub(super) fn validate(&self, owner: &RepositoryIdentity) -> Result<()> {
        owner.validate().map_err(invalid)?;
        for lease in &self._leases {
            if !lease.is_current()? {
                return Err(invalid("destination writer lease changed"));
            }
        }
        if path_identity(&parent(owner))? != self.parent || observe(owner)? != self.base {
            return Err(invalid("legacy publication changed during migration"));
        }
        Ok(())
    }
    pub(super) fn verified_prior(&self) -> bool {
        self.base.prior != Prior::Unverified
    }
    pub(super) fn admitted_direct(&self, owner: &RepositoryIdentity) -> bool {
        (self.base.direct.is_some() || self.base.interrupted.is_some())
            && self._leases.len() > usize::from(owner.storage_root.is_some())
    }
    pub(super) fn matches(&self, before: &Predecessor) -> bool {
        self.verified_prior() && &self.base == before
    }
}

fn pending(layout: &DirectLayout) -> Result<bool> {
    Ok(present(layout.db_path())?
        || present(layout.manifest_path())?
        || present(&layout.journal_path())?)
}
pub(crate) fn observe(owner: &RepositoryIdentity) -> Result<Predecessor> {
    let (db, manifest) = owner.direct_pair();
    let interrupted =
        crate::storage::maintenance::retirement_started(&owner.repo_root, &db, &manifest)?;
    let direct = if !interrupted && (present(&db)? || present(&manifest)?) {
        Some(inspect(db, manifest.clone())?)
    } else {
        None
    };
    let interrupted = if interrupted {
        Some((
            path_identity(&manifest)?,
            Sha256::digest(fs::read(manifest)?).into(),
        ))
    } else {
        None
    };
    Ok(Predecessor {
        managed: managed(owner)?,
        direct,
        interrupted,
        prior: prior(owner).unwrap_or(Prior::Unverified),
    })
}
fn prior(owner: &RepositoryIdentity) -> Result<Prior> {
    let Some(root) = &owner.storage_root else {
        return Ok(Prior::Absent);
    };
    let name = crate::storage::maintenance::MANAGED_PRIOR;
    if !present(&root.join(name))? {
        return Ok(Prior::Absent);
    }
    let dir = RootedDirectory::open_readonly_root(root, path_identity(root)?)?;
    let file = dir.open_metadata_file(name.as_bytes())?;
    let metadata = file.metadata()?;
    Ok(Prior::Observed(
        crate::storage::locks::file_identity(&file)?,
        metadata.modified()?,
        metadata.len(),
    ))
}
fn managed(owner: &RepositoryIdentity) -> Result<Option<Base>> {
    if let Some(root) = &owner.storage_root {
        let store = GraphStorage::managed(root);
        let Some(active) = store.resolve_active_read()? else {
            return Ok(None);
        };
        return inspect(active.db_path.clone(), active.manifest_path.clone()).map(Some);
    }
    Ok(None)
}
fn present(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(m) if m.is_file() => Ok(true),
        Ok(_) => Err(invalid("expected regular legacy file")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}
fn inspect(db: PathBuf, manifest: PathBuf) -> Result<Base> {
    if !present(&db)? || !present(&manifest)? {
        return Err(invalid("incomplete legacy publication"));
    }
    let bytes = fs::read(&manifest)?;
    validate_manifest(&bytes)?;
    metadata(db, bytes)
}
fn validate_manifest(bytes: &[u8]) -> Result<()> {
    let decoded: crate::protocol::NativeManifest = serde_json::from_slice(bytes)?;
    if decoded.schema_version != crate::protocol::MATERIALIZATION_MANIFEST_SCHEMA_VERSION {
        return Err(invalid(format!(
            "unsupported legacy manifest schema {}",
            decoded.schema_version
        )));
    }
    Ok(())
}
fn metadata(db: PathBuf, bytes: Vec<u8>) -> Result<Base> {
    let metadata = db.metadata()?;
    Ok(Base {
        database: path_identity(&db)?,
        path: db,
        length: metadata.len(),
        modified: metadata.modified()?,
        manifest: Sha256::digest(bytes).into(),
    })
}
