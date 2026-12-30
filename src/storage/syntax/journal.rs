//! The active reference is the sole commit point. Recovery never promotes
//! a staged generation or rolls back an already-visible successor.
use super::*;
use crate::storage::locks::{file_identity, FileIdentity, FixedControlKind};
use std::io::{ErrorKind, Write};

const NAME: &[u8] = b"publication";

#[derive(Serialize, Deserialize, PartialEq, Eq)]
struct Publication {
    version: u8,
    directory: FileIdentity,
    base: Option<Reference>,
    next: Reference,
}

#[derive(PartialEq, Eq)]
pub(super) struct Pending {
    publication: Publication,
    file: FileIdentity,
}

impl Publication {
    fn bytes(&self) -> Result<Vec<u8>> {
        let mut bytes = serde_json::to_vec(self)?;
        bytes.extend(hash(&bytes));
        Ok(bytes)
    }

    fn parse(files: &Files, bytes: &[u8]) -> Result<Self> {
        let end = bytes.len().checked_sub(32).ok_or_else(invalid)?;
        require(hash(&bytes[..end]) == bytes[end..])?;
        let record: Self = serde_json::from_slice(&bytes[..end])?;
        require(record.version == 1 && record.directory == files.0.identity())?;
        require(record.base != Some(record.next) && record.bytes()? == bytes)?;
        Ok(record)
    }
}

pub(super) fn read_pending(files: &Files) -> Result<Option<Pending>> {
    let file = match files.0.open_readonly_file(NAME) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        result => result?,
    };
    Ok(Some(Pending {
        file: file_identity(&file)?,
        publication: Publication::parse(files, &files::read(file, 1024)?)?,
    }))
}

pub(super) fn prepare(files: &Files, base: Option<Reference>, next: Reference) -> Result<Pending> {
    let dir = &files.0;
    let publication = Publication {
        version: 1,
        directory: dir.identity(),
        base,
        next,
    };
    let mut nonce = [0; 16];
    getrandom::fill(&mut nonce).map_err(|_| invalid())?;
    let temp = format!(".publication-{}", hex_lower(&nonce));
    let mut stage = dir.create_new(temp.as_bytes())?;
    let file = file_identity(&stage)?;
    stage.write_all(&publication.bytes()?)?;
    stage.sync_all()?;
    drop(stage);
    dir.rename_no_replace(temp.as_bytes(), dir, NAME, file, FixedControlKind::File)?;
    dir.sync_namespace()?;
    Ok(Pending { publication, file })
}

impl Pending {
    pub(super) fn complete(&self, files: &Files) -> Result<()> {
        let identity = self.file;
        require(read_pending(files)?.as_ref() == Some(self))?;
        files.0.unlink_file(NAME, identity)?;
        files.0.sync_namespace()?;
        Ok(())
    }
}

pub(super) fn recover(files: &Files, active: Option<Reference>, direct: bool) -> Result<()> {
    let Some(pending) = read_pending(files)? else {
        return Ok(());
    };
    require(direct)?;
    let publication = &pending.publication;
    require(active == publication.base || active == Some(publication.next))?;
    let (_lease, inventory) = files.manifest(publication.next)?;
    inventory.verify(files)?;
    require(files.active()? == active)?;
    pending.complete(files)
}
