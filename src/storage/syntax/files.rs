use super::*;
use crate::storage::locks::{path_identity, RootedDirectory};
use std::io::{ErrorKind, Read, Write};

pub(super) const LOCK: &[u8] = b"syntax-writer.lock";
pub(super) const LIMIT: usize = 64 << 20;
pub(super) struct Files(pub RootedDirectory);

impl Files {
    pub fn open(path: &Path, write: bool) -> Result<Self> {
        let id = path_identity(path)?;
        Ok(Self(if write {
            RootedDirectory::open(path, id)?
        } else {
            RootedDirectory::open_readonly_root(path, id)?
        }))
    }
    pub fn writer(&self) -> Result<File> {
        let file = match self.0.create_new(LOCK) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists => self.0.open_existing(LOCK)?,
            result => result?,
        };
        file.lock()?;
        Ok(file)
    }
    pub fn active(&self) -> Result<Option<Reference>> {
        // Atomic replacement can unlink the old inode between open and link validation.
        for _ in 0..8 {
            match self.0.open_readonly_file(b"active") {
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
                Err(e) if e.kind() == ErrorKind::InvalidInput => continue,
                result => return Reference::parse(&read(result?, 72)?).map(Some),
            }
        }
        Err(invalid())
    }
    pub fn manifest(&self, id: Reference) -> Result<(File, Inventory)> {
        let file = self
            .0
            .open_readonly_file(id.name("generation").as_bytes())?;
        file.lock_shared()?;
        let bytes = read(&file, LIMIT)?;
        require(hash(&bytes) == id.digest)?;
        let inventory: Inventory = serde_json::from_slice(&bytes)?;
        inventory.validate()?;
        require(serde_json::to_vec(&inventory)? == bytes)?;
        Ok((file, inventory))
    }
    pub fn frame(&self, id: Reference) -> Result<Vec<u8>> {
        read(
            self.0.open_readonly_file(id.name("tree").as_bytes())?,
            crate::tree_codec::COMPRESSED,
        )
    }
    fn matches_existing(&self, name: &str, bytes: &[u8]) -> Result<bool> {
        let file = self.0.open_existing(name.as_bytes())?;
        if file.metadata()?.len() != bytes.len() as u64 || read(&file, bytes.len())? != bytes {
            return Ok(false);
        }
        // An identical orphan may have been left before the original sync.
        file.sync_all()?;
        Ok(true)
    }

    // Never overwrite an orphan or conflicting object, even after an interrupted write.
    pub fn install(
        &self,
        prefix: &str,
        bytes: &[u8],
        reserved: Option<Reference>,
    ) -> Result<Reference> {
        let digest = hash(bytes);
        // A missing active name must remain unreachable even on a failed repair.
        let candidates = (0..1024).map(|slot| Reference { digest, slot });
        for id in candidates.filter(|id| Some(*id) != reserved) {
            let name = id.name(prefix);
            match self.0.create_new(name.as_bytes()) {
                Ok(mut file) => {
                    file.write_all(bytes)?;
                    file.sync_all()?;
                    return Ok(id);
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                    if self.matches_existing(&name, bytes)? {
                        return Ok(id);
                    }
                }
                Err(e) => return Err(e.into()),
            }
        }
        Err(invalid())
    }
}

pub(super) fn read(mut file: impl Read, limit: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    (&mut file).take(limit as u64 + 1).read_to_end(&mut bytes)?;
    require(bytes.len() <= limit)?;
    Ok(bytes)
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Reference {
    pub digest: Hash,
    slot: u32,
}
impl Reference {
    pub(super) fn name(self, prefix: &str) -> String {
        format!("{prefix}-{}-{}", hex_lower(&self.digest), self.slot)
    }
    pub fn bytes(self) -> Vec<u8> {
        let mut out = b"CBG1".to_vec();
        out.extend(self.digest);
        out.extend(self.slot.to_le_bytes());
        out.extend(hash(&out));
        out
    }
    fn parse(bytes: &[u8]) -> Result<Self> {
        require(
            bytes.len() == 72 && bytes.starts_with(b"CBG1") && hash(&bytes[..40]) == bytes[40..],
        )?;
        Ok(Self {
            digest: bytes[4..36].try_into().map_err(|_| invalid())?,
            slot: u32::from_le_bytes(bytes[36..40].try_into().map_err(|_| invalid())?),
        })
    }
}
