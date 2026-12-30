use super::*;
use crate::storage::{direct::DirectStore, layout::direct::DirectLayout, managed::GraphStorage};

pub(super) struct Authority {
    _leases: Vec<WriterLease>,
    base: (Option<Base>, Option<Base>),
    parent: FileIdentity,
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
    let mut leases = Vec::new();
    if let Some(root) = &owner.storage_root {
        leases.push(GraphStorage::managed(root).syntax_authority()?);
    }
    let (db, manifest) = owner.direct_pair();
    let layout = DirectLayout::new(db, manifest);
    if owner.storage_root.is_none() || pending(&layout)? {
        leases.push(DirectStore::new(layout)?.syntax_authority()?);
    }
    Ok(Authority {
        _leases: leases,
        base: observe(owner)?,
        parent: path_identity(&parent(owner))?,
    })
}
impl Authority {
    pub(super) fn validate(&self, owner: &RepositoryIdentity) -> Result<()> {
        owner.validate().map_err(invalid)?;
        if path_identity(&parent(owner))? != self.parent || observe(owner)? != self.base {
            return Err(invalid("legacy publication changed during migration"));
        }
        Ok(())
    }
    pub(super) fn has_legacy(&self) -> bool {
        self.base.0.is_some() || self.base.1.is_some()
    }
}

fn pending(layout: &DirectLayout) -> Result<bool> {
    Ok(present(layout.db_path())?
        || present(layout.manifest_path())?
        || present(&layout.journal_path())?)
}
fn observe(owner: &RepositoryIdentity) -> Result<(Option<Base>, Option<Base>)> {
    let (db, manifest) = owner.direct_pair();
    let direct = if present(&db)? || present(&manifest)? {
        Some(inspect(db, manifest)?)
    } else {
        None
    };
    Ok((managed(owner)?, direct))
}
fn managed(owner: &RepositoryIdentity) -> Result<Option<Base>> {
    if let Some(root) = &owner.storage_root {
        let store = GraphStorage::managed(root);
        let Some(active) = store.read_active_generation()? else {
            return Ok(None);
        };
        let paths = store.layout().generation(&active.generation_id)?;
        return inspect(paths.db_path(), paths.manifest_path()).map(Some);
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
