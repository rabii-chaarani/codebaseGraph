use super::*;
use crate::storage::locks::{file_identity, path_identity};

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
    ) -> Result<(Option<Reference>, SyntaxRefresh)> {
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

    fn stage(&self, bytes: &[u8]) -> Result<Reference> {
        let next = self.files.install("generation", bytes, self.base)?;
        self.files.0.sync_namespace()?;
        // Inventory::prepare indexes frames decoded from disk. Check the
        // installed inventory against that exact set of receipts and postings.
        self.verify_staged(next)?;
        Ok(next)
    }

    fn verify_staged(&self, id: Reference) -> Result<()> {
        let (_lease, inventory) = self.files.manifest(id)?;
        inventory.verify(&self.files)
    }
    fn finish(
        &self,
        next: Option<Reference>,
        direct: bool,
        validate: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        let pending = next
            .filter(|_| direct)
            .map(|id| journal::prepare(&self.files, self.base, id))
            .transpose()?;
        validate()?;
        self.verify_commit(next, &pending)?;
        self.commit(next, pending)
    }

    fn verify_commit(
        &self,
        next: Option<Reference>,
        pending: &Option<journal::Pending>,
    ) -> Result<()> {
        if let Some(id) = next {
            self.verify_staged(id)?;
        }
        require(journal::read_pending(&self.files)?.as_ref() == pending.as_ref())?;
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
