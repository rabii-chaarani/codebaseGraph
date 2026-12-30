//! The original current pointer becomes a durable, no-replace recovery
//! reference. Keep it and the generation's ownership/coordination receipts
//! after payload disposal. Neither a directory name nor READY is authority.
use super::{leaf_hash::hash_leaf, leaf_source, names::NAMES};
use crate::{
    error::NativeError,
    storage::{
        layout::{
            generation::GenerationPaths,
            managed::{current::read_named, ManagedLayout},
        },
        locks::{path_identity, FixedControlKind, FixedFileStamp, LockedFile, RootedDirectory},
        maintenance::{
            collection::budget::CleanupMemory,
            lifecycle::{
                generation_gate::{
                    error::invalid,
                    files::{generation::open_generation, native_lock::observe_native_lock},
                    names::resource::{resource_name, resource_name_for},
                    receipts::{
                        disposition::{observe_generation_disposition, GenerationDisposition},
                        origin::{
                            format::ORIGIN_BYTES, model::Origin, name::ORIGIN_NAME,
                            read::read_origin,
                        },
                    },
                },
                ownership::{observe_reference_epoch, EpochObservation, ReferenceDomain},
                syntax_retirement::{begin, exclusive, present, Disposal},
            },
        },
    },
};
use std::path::Path;

const CURRENT: &[u8] = b"active.json";
pub(crate) const PRIOR: &str = ".syntax-prior.json";
type Result<T> = std::result::Result<T, NativeError>;

fn controls(paths: &GenerationPaths, origin: &Origin) -> Result<Vec<LockedFile>> {
    let mut locks = Vec::new();
    let db = resource_name();
    let manifest = resource_name_for(b"manifest.json");
    for (name, expected) in [
        (b"lease.lock".as_slice(), origin.lease),
        (b".database-use-family.lock", origin.family),
        (&db, origin.resource),
        (&manifest, origin.manifest_resource),
    ] {
        let name = std::str::from_utf8(name).map_err(|_| invalid("invalid lock name"))?;
        let lock = exclusive(&paths.root().join(name))?;
        if lock.identity()? != expected {
            return Err(invalid("generation lease changed"));
        }
        locks.push(lock);
    }
    if let Some(expected) = origin.native_lock {
        let lock = exclusive(&paths.root().join("graph.ldb.lock"))?;
        if lock.identity()? != expected {
            return Err(invalid("native lease changed"));
        }
        locks.push(lock);
    }
    Ok(locks)
}

fn check_names(directory: &RootedDirectory, origin: &Origin) -> Result<()> {
    let db = resource_name();
    let manifest = resource_name_for(b"manifest.json");
    let controls = [
        b"lease.lock".as_slice(),
        b".database-use-family.lock",
        &db,
        &manifest,
        b"graph.ldb.lock",
        ORIGIN_NAME,
    ];
    let mut unknown = false;
    directory.visit_entries(&mut [0; 4096], &mut |name| {
        unknown |= !controls.contains(&name) && !NAMES[..origin.leaves.len()].contains(&name);
        Ok(())
    })?;
    if unknown || observe_native_lock(directory)? != origin.native_lock {
        return Err(invalid("generation has unknown entries"));
    }
    Ok(())
}
fn verify(directory: &RootedDirectory, origin: &Origin, resuming: bool) -> Result<Vec<usize>> {
    check_names(directory, origin)?;
    let mut selected = Vec::new();
    for (index, leaf) in origin.leaves.iter().enumerate() {
        match directory.open_readonly_file(NAMES[index]) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && (resuming || leaf.is_none()) => {
                continue
            }
            result => drop(result?),
        }
        let bound = leaf.ok_or_else(|| invalid("unexpected generation payload"))?;
        hash_leaf(directory, index, bound).map_err(|_| invalid("generation payload changed"))?;
        selected.push(index);
    }
    Ok(selected)
}

/// FINAL discovery needs the original current pointer until all older
/// generations have been collected. Unknown siblings also keep it pinned.
fn sole_generation(root: &RootedDirectory, paths: &GenerationPaths) -> Result<bool> {
    let expected = paths
        .root()
        .file_name()
        .ok_or_else(|| invalid("invalid generation directory"))?
        .as_encoded_bytes();
    let mut unique = true;
    root.open_directory_readonly(b"generations")?
        .visit_entries(&mut [0; 4096], &mut |name| {
            unique &= name == expected;
            Ok(())
        })?;
    Ok(unique)
}

struct Generation {
    root: RootedDirectory,
    directory: RootedDirectory,
    paths: GenerationPaths,
    origin: Origin,
    receipt: [u8; ORIGIN_BYTES],
    pointer: ([u8; 128], u8, FixedFileStamp),
    locks: Vec<LockedFile>,
}

pub(in crate::storage::maintenance::lifecycle) fn retire_managed(
    path: &Path,
    writer: &mut Disposal<'_>,
    memory: &CleanupMemory,
) -> Result<bool> {
    let layout = ManagedLayout::new(path);
    let resume = present(&path.join(PRIOR))?;
    let active = present(&layout.active_pointer_path())?;
    if resume == active {
        return Ok(active
            || std::fs::read_dir(layout.generations_root())?
                .next()
                .is_some());
    }
    dispose_generation(&layout, resume, writer, memory)
}

fn dispose_generation(
    layout: &ManagedLayout,
    resume: bool,
    writer: &mut Disposal<'_>,
    memory: &CleanupMemory,
) -> Result<bool> {
    let name = if resume { PRIOR.as_bytes() } else { CURRENT };
    let domain = ReferenceDomain::managed(layout)?;
    let EpochObservation::Verified(epoch) = observe_reference_epoch(&domain)? else {
        return Ok(true);
    };
    let mut generation = Generation::open(layout, name, memory)?;
    let selected = verify(&generation.directory, &generation.origin, resume)?;
    if selected.is_empty() {
        return Ok(false);
    }
    let mutation = begin(&domain, &epoch)?;
    writer.verify()?;
    generation.detach_if_current(name, &domain)?;
    for index in selected {
        if mutation.artifact_root_producer_capability()?.is_none() {
            return Ok(true);
        }
        generation.recheck(PRIOR.as_bytes(), &domain)?;
        writer.verify()?;
        generation.unlink(index, layout)?;
    }
    Ok(false)
}

pub(super) fn verified_prior(path: &Path, memory: &CleanupMemory) -> bool {
    let layout = ManagedLayout::new(path);
    let Ok(generation) = Generation::open(&layout, PRIOR.as_bytes(), memory) else {
        return false;
    };
    matches!(present(&layout.active_pointer_path()), Ok(false))
        && verify(&generation.directory, &generation.origin, true)
            .is_ok_and(|selected| selected.is_empty())
}

impl Generation {
    fn open(layout: &ManagedLayout, name: &[u8], memory: &CleanupMemory) -> Result<Self> {
        let state = exclusive(&layout.state_lock_path())?;
        let path = layout.storage_root();
        let root = RootedDirectory::open(path, path_identity(path)?)?;
        let pointer = read_named(&root, name)?;
        let (id, len, _) = pointer;
        let generation =
            std::str::from_utf8(&id[..len as usize]).map_err(|_| invalid("invalid generation"))?;
        let paths = layout.generation(generation)?;
        let directory = open_generation(&root, &id, len)?;
        let (origin, receipt, _) = read_origin(&directory, root.identity())?;
        if origin.generation != id
            || origin.generation_len != len
            || !sole_generation(&root, &paths)?
            || origin.writer != path_identity(&layout.writer_lock_path())?
            || observe_generation_disposition(path, &paths, memory)?
                != GenerationDisposition::Published
        {
            return Err(invalid("managed generation not eligible"));
        }
        let mut locks = controls(&paths, &origin)?;
        locks.push(state);
        Ok(Self {
            root,
            directory,
            paths,
            origin,
            receipt,
            pointer,
            locks,
        })
    }
    fn recheck(&self, name: &[u8], domain: &ReferenceDomain) -> Result<()> {
        if !domain.revalidate()?
            || !sole_generation(&self.root, &self.paths)?
            || read_named(&self.root, name)? != self.pointer
            || self
                .locks
                .iter()
                .any(|l| !matches!(l.is_current(), Ok(true)))
            || path_identity(self.paths.root())? != self.origin.directory
            || read_origin(&self.directory, self.root.identity())?.1 != self.receipt
        {
            return Err(invalid("managed retirement binding changed"));
        }
        check_names(&self.directory, &self.origin)
    }
    fn detach_if_current(&mut self, name: &[u8], domain: &ReferenceDomain) -> Result<()> {
        self.recheck(name, domain)?;
        if name != CURRENT {
            return Ok(());
        }
        let before = self.pointer;
        self.root.rename_no_replace(
            CURRENT,
            &self.root,
            PRIOR.as_bytes(),
            before.2.identity(),
            FixedControlKind::File,
        )?;
        self.root.sync_namespace()?;
        let next = read_named(&self.root, PRIOR.as_bytes())?;
        if next.0 != before.0 || next.1 != before.1 || next.2.identity() != before.2.identity() {
            return Err(invalid("managed prior pointer changed"));
        }
        self.pointer = next;
        Ok(())
    }
    fn unlink(&self, index: usize, layout: &ManagedLayout) -> Result<()> {
        let bound = self.origin.leaves[index].ok_or_else(|| invalid("unbound payload"))?;
        if present(&layout.active_pointer_path())? {
            return Err(invalid("new managed generation appeared"));
        }
        let (_file, _) = leaf_source::open(&self.directory, index, bound)
            .map_err(|_| invalid("generation changed during retirement"))?;
        self.directory.unlink_file(NAMES[index], bound.id)?;
        self.directory.sync_namespace()?;
        Ok(())
    }
}
