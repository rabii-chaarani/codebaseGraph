use super::*;
#[path = "cache.rs"]
mod cache;
use crate::storage::maintenance::lifecycle::ownership::single_registration;
#[cfg(test)]
thread_local! {
    pub(super) static REPLACE_AFTER_PAIR: std::cell::Cell<Option<std::path::PathBuf>> = const { std::cell::Cell::new(None) };
    pub(super) static INTERRUPT_AFTER_DATABASE:std::cell::Cell<bool>=const { std::cell::Cell::new(false) };
}
use crate::storage::{
    layout::{
        generation::file_evidence::stamp::stamp,
        sidecars::{direct_bundle_paths, DIRECT_DB_SIDECAR_SUFFIXES},
    },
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

// Search indexes are optional readers of the database, never disposal authority.
// Keep their bytes intact. Unknown or changing bundles block retirement.
fn companions(layout: &DirectLayout, parent: &RootedDirectory) -> Result<Vec<FixedFileStamp>> {
    let paths = direct_bundle_paths(layout.db_path());
    let mut stamps = Vec::new();
    for (path, suffix) in paths.iter().skip(1).zip(DIRECT_DB_SIDECAR_SUFFIXES) {
        if !present(path)? {
            continue;
        }
        let name = path.file_name().ok_or_else(|| invalid("invalid sidecar"))?;
        if !suffix.starts_with("search.") {
            return Err(invalid("Direct sidecar remains protected"));
        }
        stamps.push(stamp(&parent.open_readonly_file(name.as_encoded_bytes())?)?);
    }
    if !stamps.is_empty() && stamps.len() != 6 {
        return Err(invalid("incomplete search bundle"));
    }
    Ok(stamps)
}

struct DirectRetirement<'a> {
    layout: &'a DirectLayout,
    name: &'a [u8],
    domain: ReferenceDomain,
    pair: Pair,
    locks: Vec<LockedFile>,
    companions: Vec<FixedFileStamp>,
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
    if let Some(proof) = &database {
        guard.unlink_database(proof.association.database_stamp(), &mutation)?;
        #[cfg(test)]
        if INTERRUPT_AFTER_DATABASE.replace(false) {
            return Ok(true);
        }
    }
    writer.verify()?;
    guard.finish(&mutation)?;
    #[cfg(test)]
    if let Some(path) = REPLACE_AFTER_PAIR.take() {
        std::fs::write(path, b"changed after retirement")?;
    }
    if let Some(proof) = database {
        guard.retire_partitions(&proof, writer, &mutation)?;
    }
    Ok(false)
}

impl<'a> DirectRetirement<'a> {
    fn finish(&mut self, mutation: &ReferenceMutation<'_>) -> Result<()> {
        self.recheck(mutation)?;
        if present(self.layout.db_path())? {
            return Err(invalid("database reappeared"));
        }
        self.pair
            .parent
            .unlink_file(b"manifest.json", self.manifest.identity())?;
        self.pair.parent.sync_namespace()?;
        self.pair.finish()
    }
    fn open(layout: &'a DirectLayout, memory: &CleanupMemory) -> Result<Self> {
        let pair = Pair::open(layout)?;
        let locks = controls(layout, memory)?;
        let companions = companions(layout, &pair.parent)?;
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
            companions,
            manifest,
        })
    }
    fn verify_database(
        &self,
        repo: &Path,
        epoch: ReferenceEpoch,
        memory: &CleanupMemory,
    ) -> Result<Option<association::Verified>> {
        if !present(self.layout.db_path())? && self.pair.retiring() {
            return Ok(None);
        }
        let file = self.pair.parent.open_readonly_file(self.name)?;
        if file_identity(&file)? != self.pair.database() {
            return Err(invalid("Direct database replaced"));
        }
        let manifest = self.pair.parent.open_readonly_file(b"manifest.json")?;
        let proof = association::verify(repo, &self.domain, epoch, file, manifest, memory)?;
        if proof.association.manifest_stamp() != self.manifest {
            return Err(invalid("Direct manifest changed"));
        }
        Ok(Some(proof))
    }
    fn recheck(&self, mutation: &ReferenceMutation<'_>) -> Result<()> {
        self.pair.current(self.layout)?;
        if self.pair.manifest()? != self.manifest {
            return Err(invalid("Direct manifest changed"));
        }
        self.check_guards(mutation)
    }
    fn check_guards(&self, mutation: &ReferenceMutation<'_>) -> Result<()> {
        if self
            .locks
            .iter()
            .any(|lock| !matches!(lock.is_current(), Ok(true)))
            || !self.domain.revalidate()?
            || mutation.artifact_root_producer_capability()?.is_none()
            || !single_registration(&self.pair.parent, self.layout)?
            || companions(self.layout, &self.pair.parent)? != self.companions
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
