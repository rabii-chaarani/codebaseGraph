use super::*;
use crate::storage::maintenance::lifecycle::ownership::single_registration;
#[cfg(test)]
thread_local! {
    pub(super) static INTERRUPT_AFTER_DATABASE:std::cell::Cell<bool>=const { std::cell::Cell::new(false) };
}
use crate::storage::{
    layout::{generation::file_evidence::stamp::stamp, sidecars::direct_bundle_paths},
    locks::{file_identity, FixedFileStamp},
    maintenance::lifecycle::ownership::prepare_automatic_direct,
};
fn eligible(repo: &Path, layout: &DirectLayout) -> bool {
    let state = repo.join(".codebaseGraph");
    layout.db_path().parent() == Some(state.as_path())
        && layout.manifest_path() == state.join("manifest.json")
        && crate::storage::inventory::real_path(&state)
}

pub(crate) fn retirement_started(repo: &Path, db: &Path, manifest: &Path) -> Result<bool> {
    let layout = DirectLayout::new(db, manifest);
    if !eligible(repo, &layout)
        || present(db)?
        || !present(manifest)?
        || present(&layout.journal_path())?
    {
        return Ok(false);
    }
    Ok(Pair::open(&layout).is_ok_and(|pair| pair.retiring() && pair.manifest().is_ok()))
}

fn controls(layout: &DirectLayout, memory: &CleanupMemory) -> Result<Vec<LockedFile>> {
    for path in direct_bundle_paths(layout.db_path()).iter().skip(1) {
        if present(path)? {
            return Err(invalid("Direct sidecar remains protected"));
        }
    }
    let db = layout.db_path();
    let manifest = layout.manifest_path();
    let (parent, resource) = database_lock_path(db, false)?;
    let locks = vec![
        exclusive(&parent.join(".database-use-family.lock"))?,
        exclusive(&resource)?,
        exclusive(&database_lock_path(manifest, false)?.1)?,
    ];
    if !matches!(prepare_automatic_direct(db, manifest, memory), Ok(Some(_))) {
        return Err(invalid("unverified Direct creation scope"));
    }
    Ok(locks)
}

struct DirectRetirement<'a> {
    layout: &'a DirectLayout,
    name: &'a [u8],
    domain: ReferenceDomain,
    pair: Pair,
    locks: Vec<LockedFile>,
    manifest: FixedFileStamp,
}

pub(super) fn retire(
    repo: &Path,
    layout: &DirectLayout,
    writer: &mut Disposal<'_>,
    memory: &CleanupMemory,
) -> Result<bool> {
    if !eligible(repo, layout) {
        return Ok(true);
    }
    let mut guard = DirectRetirement::open(layout, memory)?;
    let EpochObservation::Verified(epoch) = observe_reference_epoch(&guard.domain)? else {
        return Ok(true);
    };
    let database = guard.verify_database(repo, epoch.clone(), memory)?;
    let mutation = begin(&guard.domain, &epoch)?;
    writer.verify()?;
    guard.recheck(&mutation)?;
    if let Some(before) = database {
        guard.unlink_database(before, &mutation)?;
        #[cfg(test)]
        if INTERRUPT_AFTER_DATABASE.replace(false) {
            return Ok(true);
        }
    }
    writer.verify()?;
    guard.finish(&mutation)
}

impl<'a> DirectRetirement<'a> {
    fn finish(mut self, mutation: &ReferenceMutation<'_>) -> Result<bool> {
        self.recheck(mutation)?;
        if present(self.layout.db_path())? {
            return Ok(true);
        }
        self.pair
            .parent
            .unlink_file(b"manifest.json", self.manifest.identity())?;
        self.pair.parent.sync_namespace()?;
        self.pair.finish()?;
        Ok(false)
    }
    fn open(layout: &'a DirectLayout, memory: &CleanupMemory) -> Result<Self> {
        let pair = Pair::open(layout)?;
        let locks = controls(layout, memory)?;
        if !single_registration(&pair.parent, layout)? {
            return Err(invalid("ambiguous Direct registration"));
        }
        let domain = ReferenceDomain::direct(layout)?;
        let name = layout
            .db_path()
            .file_name()
            .ok_or_else(|| invalid("Direct name missing"))?
            .as_encoded_bytes();
        let manifest = pair.manifest()?;
        Ok(Self {
            layout,
            name,
            domain,
            pair,
            locks,
            manifest,
        })
    }
    fn verify_database(
        &self,
        repo: &Path,
        epoch: ReferenceEpoch,
        memory: &CleanupMemory,
    ) -> Result<Option<FixedFileStamp>> {
        if !present(self.layout.db_path())? && self.pair.retiring() {
            return Ok(None);
        }
        let file = self.pair.parent.open_readonly_file(self.name)?;
        if file_identity(&file)? != self.pair.database() {
            return Err(invalid("Direct database replaced"));
        }
        let manifest = self.pair.parent.open_readonly_file(b"manifest.json")?;
        let proof = association::verify(repo, &self.domain, epoch, file, manifest, memory)?;
        if proof.manifest_stamp() != self.manifest {
            return Err(invalid("Direct manifest changed"));
        }
        Ok(Some(proof.database_stamp()))
    }
    fn recheck(&self, mutation: &ReferenceMutation<'_>) -> Result<()> {
        self.pair.current(self.layout)?;
        if self
            .locks
            .iter()
            .any(|lock| !matches!(lock.is_current(), Ok(true)))
            || !self.domain.revalidate()?
            || mutation.artifact_root_producer_capability()?.is_none()
            || !single_registration(&self.pair.parent, self.layout)?
            || self.pair.manifest()? != self.manifest
        {
            return Err(invalid("Direct retirement binding changed"));
        }
        Ok(())
    }
    fn unlink_database(
        &mut self,
        before: FixedFileStamp,
        mutation: &ReferenceMutation<'_>,
    ) -> Result<()> {
        self.pair.start(self.manifest)?;
        self.recheck(mutation)?;
        if stamp(&self.pair.parent.open_readonly_file(self.name)?)? != before {
            return Err(invalid("Direct database changed"));
        }
        self.pair.parent.unlink_file(self.name, before.identity())?;
        self.pair.parent.sync_namespace()?;
        Ok(())
    }
}
