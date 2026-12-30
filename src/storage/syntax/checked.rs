use super::*;
use crate::storage::locks::{file_identity, path_identity};

use crate::storage::locks::{FixedControlKind, FixedFileStamp};
struct Staged {
    id: Reference,
    receipts: Vec<(String, FixedFileStamp)>,
}
impl Staged {
    fn verify(files: &Files, id: Reference) -> Result<Self> {
        let name = id.name("generation");
        let generation = stamp(files, name)?;
        let (_lease, inventory) = files.manifest(id)?;
        let mut receipts = vec![generation];
        for name in inventory.frame_names() {
            receipts.push(stamp(files, name)?);
        }
        inventory.verify(files)?;
        Ok(Self { id, receipts })
    }
    fn recheck(&self, files: &Files) -> Result<()> {
        for (name, expected) in &self.receipts {
            let file = files.0.open_readonly_file(name.as_bytes())?;
            expected.recheck(&file).map_err(|_| invalid())?;
        }
        Ok(())
    }
}
fn stamp(files: &Files, name: String) -> Result<(String, FixedFileStamp)> {
    let file = files.0.open_readonly_file(name.as_bytes())?;
    let expected = FixedFileStamp::capture(&file, FixedControlKind::File).map_err(|_| invalid())?;
    Ok((name, expected))
}

impl Writer<'_> {
    pub(crate) fn recover_direct(&self) -> Result<()> {
        self.check_base()?;
        journal::recover(&self.files, self.base, true)
    }
    pub(crate) fn publish_checked(
        self,
        inputs: Vec<SyntaxInput>,
        direct: bool,
        validate: impl FnOnce() -> Result<()>,
    ) -> Result<SyntaxRefresh> {
        self.check_base()?;
        journal::recover(&self.files, self.base, direct)?;
        let old = self.previous()?;
        let (next, report) = self.candidate(old.as_ref().map(|(_, i)| i), inputs)?;
        self.finish(next, direct, validate)?;
        Ok(report)
    }

    fn candidate(
        &self,
        old: Option<&Inventory>,
        inputs: Vec<SyntaxInput>,
    ) -> Result<(Option<Staged>, SyntaxRefresh)> {
        let (inventory, parsed) = Inventory::prepare(&self.files, old, inputs)?;
        let bytes = serde_json::to_vec(&inventory)?;
        require(bytes.len() <= files::LIMIT)?;
        let generation = hash(&bytes);
        let published = self.base.map(|id| id.digest) != Some(generation) || old.is_none();
        let next = published.then(|| self.stage(&bytes)).transpose()?;
        let report = SyntaxRefresh {
            generation,
            parsed,
            published,
        };
        Ok((next, report))
    }

    fn check_base(&self) -> Result<()> {
        require(path_identity(self.root)? == self.files.0.identity())?;
        let live = self.files.0.open_readonly_file(files::LOCK)?;
        require(file_identity(&live)? == file_identity(&self.lease)?)?;
        require(self.files.active()? == self.base)
    }

    fn stage(&self, bytes: &[u8]) -> Result<Staged> {
        let next = self.files.install("generation", bytes, self.base)?;
        self.files.0.sync_namespace()?;
        // Inventory::prepare indexes frames decoded from disk. Check the
        // installed inventory against that exact set of receipts and postings.
        Staged::verify(&self.files, next)
    }

    fn finish(
        &self,
        staged: Option<Staged>,
        direct: bool,
        validate: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        let next = staged.as_ref().map(|s| s.id);
        let pending = next
            .filter(|_| direct)
            .map(|id| journal::prepare(&self.files, self.base, id))
            .transpose()?;
        validate()?;
        self.verify_commit(staged, pending.as_ref())?;
        self.commit(next, pending)
    }

    fn verify_commit(
        &self,
        staged: Option<Staged>,
        pending: Option<&journal::Pending>,
    ) -> Result<()> {
        // The full decode precedes source validation. Recheck immutable file
        // identity, links, length, modification time and change time last.
        if let Some(candidate) = staged {
            if let Err(error) = candidate.recheck(&self.files) {
                self.check_base()?;
                if let Some(ours) = pending {
                    ours.complete(&self.files)?;
                }
                return Err(error);
            }
        }
        require(journal::read_pending(&self.files)?.as_ref() == pending)?;
        self.check_base()
    }
    fn commit(&self, next: Option<Reference>, pending: Option<journal::Pending>) -> Result<()> {
        if let Some(id) = next {
            atomic::write_bytes_atomically(&self.root.join("active"), &id.bytes())?;
        }
        if let Some(record) = pending {
            record.complete(&self.files)?;
        }
        Ok(())
    }
}

impl Writer<'_> {
    pub(in crate::storage) fn verify_successor(&self, expected: &str) -> Result<()> {
        self.retirement_ready()?;
        require(crate::hash::hex_lower(&self.base.ok_or_else(invalid)?.digest) == expected)
    }
    /// Hold the syntax writer and verify the durable successor again after
    /// publication. An outstanding Direct journal always defers disposal.
    pub(in crate::storage) fn retirement_ready(&self) -> Result<()> {
        self.check_base()?;
        require(journal::read_pending(&self.files)?.is_none())?;
        let active = self.base.ok_or_else(invalid)?;
        let staged = Staged::verify(&self.files, active)?;
        self.files.0.sync_namespace()?;
        self.verify_commit(Some(staged), None)?;
        let repo = self
            .root
            .parent()
            .and_then(Path::parent)
            .ok_or_else(invalid)?;
        verify_owner(&self.files.0, path_identity(repo)?)
    }
}
