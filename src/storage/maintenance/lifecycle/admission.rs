//! Bounded mutation admission. Prepared values own advisory facts/buffers only;
//! actual non-Send guards exist solely during a borrowed hot-frame callback.
mod canonical;
mod confirmation;
mod target;

pub(crate) use target::{prepare_target_binding, PreparedTargetBinding};

pub(in crate::storage) use confirmation::legacy_confirmation_version_from_records;
pub(crate) use confirmation::{
    capture_legacy_confirmation_source, prepare_legacy_confirmation_source,
    LegacyConfirmationSource, PreparedLegacyConfirmationSource,
};

pub(crate) use canonical::{prepare_canonical, with_prepared_canonical};

use crate::storage::inventory::MaintenanceTarget;
use std::path::{Path, PathBuf};
use {
    crate::storage::layout::direct::DirectLayout, crate::storage::layout::managed::ManagedLayout,
};
use {
    crate::storage::locks::open_fixed_control, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlKind as Kind,
    crate::storage::locks::FixedControlProblem as Problem,
    crate::storage::locks::FixedControlScratch, crate::storage::locks::FixedFileStamp,
    crate::storage::locks::FixedLockedFile, crate::storage::locks::LockMode,
    crate::storage::locks::RootedDirectory,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::MutationGrant,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};
use {
    crate::storage::maintenance::inspection::projection::project_binding,
    crate::storage::maintenance::inspection::projection::BoundConfiguration,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
};
use {
    crate::storage::maintenance::lifecycle::ownership,
    crate::storage::maintenance::lifecycle::ownership::CanonicalEpochAdvance,
    crate::storage::maintenance::lifecycle::ownership::EpochLock,
    crate::storage::maintenance::lifecycle::ownership::PreparedEpoch,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

pub(crate) type AdmissionError = FixedControlError;
pub(crate) type EpochAdvance = CanonicalEpochAdvance;
fn invalid(problem: Problem) -> AdmissionError {
    AdmissionError::Invalid(problem)
}
fn projection(error: ProjectionFailure) -> AdmissionError {
    match error {
        ProjectionFailure::Resource(error) => AdmissionError::Resource(error),
        _ => invalid(Problem::InvalidRecord),
    }
}
#[derive(Clone)]
struct Entry {
    path: PathBuf,
    kind: Kind,
    stamp: Option<FixedFileStamp>,
}
impl Entry {
    fn prepare(
        path: PathBuf,
        kind: Kind,
        optional: bool,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, AdmissionError> {
        let stamp = match open_fixed_control(&path, kind, false, scratch) {
            Ok(file) => Some(FixedFileStamp::capture(&file, kind)?),
            Err(AdmissionError::Io(error))
                if optional && error.kind() == std::io::ErrorKind::NotFound =>
            {
                None
            }
            Err(error) => return Err(error),
        };
        Ok(Self { path, kind, stamp })
    }
    fn check(
        &self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        check_entry(&self.path, self.kind, self.stamp, scratch, grant)
    }
    fn lock(
        &self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<FixedLockedFile, AdmissionError> {
        grant.take_entry()?;
        let file = open_fixed_control(&self.path, Kind::File, true, scratch)?;
        self.stamp
            .ok_or_else(|| invalid(Problem::InvalidRecord))?
            .recheck(&file)?;
        FixedLockedFile::try_lock(file, LockMode::Exclusive)?.ok_or_else(|| invalid(Problem::Busy))
    }
}
fn check_entry(
    path: &Path,
    kind: Kind,
    stamp: Option<FixedFileStamp>,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    grant.take_entry()?;
    check_entry_identity(path, kind, stamp, scratch)
}
fn check_entry_identity(
    path: &Path,
    kind: Kind,
    stamp: Option<FixedFileStamp>,
    scratch: &mut FixedControlScratch,
) -> Result<(), AdmissionError> {
    match (open_fixed_control(path, kind, false, scratch), stamp) {
        (Ok(file), Some(stamp)) => stamp.recheck(&file),
        (Err(AdmissionError::Io(error)), None) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(())
        }
        (Err(error), _) => Err(error),
        _ => Err(invalid(Problem::Changed)),
    }
}

/// OWNED and movable preparation. No self references or storage authority.
pub(crate) struct PreparedCanonical {
    epoch: PreparedEpoch,
    binding: BoundConfiguration,
    repository: Entry,
    state: Entry,
    locks: [Option<Entry>; 10],
    selector_index: usize,
    root: Entry,
    destination: Entry,
    publisher_binding: Entry,
    origin: RootOriginBinding,
    workers: Entry,
    phases: Entry,
    worker_state: Entry,
    direct: bool,
    read: ReservedBytes,
    scratch: FixedControlScratch,
    directory_scratch: [u8; 4096],
    _floor: MemoryReservation,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RootOriginBinding {
    pub(crate) root: crate::storage::locks::FileIdentity,
    pub(crate) coordination: crate::storage::locks::FileIdentity,
    pub(crate) incarnation: [u8; 32],
    pub(crate) cohort: crate::storage::locks::FileIdentity,
    pub(crate) publication_binding: crate::storage::locks::FileIdentity,
}
pub(crate) struct CanonicalMutation<'a> {
    directory: &'a RootedDirectory,
    root_use: &'a FixedLockedFile,
    selector: &'a FixedLockedFile,
    origin: RootOriginBinding,
    advance: EpochAdvance,
    _same_thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl CanonicalMutation<'_> {
    pub(crate) fn directory(&self) -> &RootedDirectory {
        self.directory
    }
    pub(crate) fn origin_scope(&self) -> RootOriginBinding {
        self.origin
    }
    pub(crate) fn epoch(&self) -> EpochAdvance {
        self.advance
    }
}

pub(crate) fn observe_maintenance_binding(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<[u8; 32], AdmissionError> {
    let mut binding = prepare_target_binding(target, memory)?;
    if binding.is_legacy() {
        return Err(invalid(Problem::InvalidRecord));
    }
    binding.is_current()?;
    Ok(binding.digest())
}

#[cfg(test)]
pub(crate) mod tests;

impl PreparedCanonical {
    /// Advisory origin facts for offslot receipt/journal preparation; this
    /// getter does not transfer any current namespace authority.
    pub(crate) fn origin_scope(&self) -> RootOriginBinding {
        self.origin
    }
}

pub(crate) struct PreparedPrivateMetadata {
    origin: RootOriginBinding,
    coordination_header: [u8; crate::storage::locks::COORDINATION_HEADER_BYTES],
    root: Entry,
    root_use: Entry,
    cohort: Entry,
    binding: Entry,
    selector: Entry,
    data: [Entry; 2],
    data_files: [std::fs::File; 2],
    stream: Entry,
    stream_file: std::fs::File,
    images: ReservedBytes,
    read: ReservedBytes,
    scratch: MemoryBox<FixedControlScratch>,
    committed: Option<crate::storage::maintenance::lifecycle::controls::CommitFact>,
    recovery: crate::storage::maintenance::lifecycle::controls::RecoveryStep,
    _epoch: MemoryBox<PreparedEpoch>,
    _binding: MemoryBox<BoundConfiguration>,
    _floor: MemoryReservation,
}
impl PreparedPrivateMetadata {
    pub(crate) fn origin_scope(&self) -> RootOriginBinding {
        self.origin
    }
    pub(crate) fn committed(
        &self,
    ) -> Option<crate::storage::maintenance::lifecycle::controls::CommitFact> {
        self.committed
    }
    pub(crate) fn recovery(
        &self,
    ) -> crate::storage::maintenance::lifecycle::controls::RecoveryStep {
        self.recovery
    }
    pub(crate) fn stream_len(&self) -> u64 {
        self.stream.stamp.unwrap().len()
    }
    pub(crate) fn payload(&self) -> Option<&[u8]> {
        let commit = self.committed?;
        let begin = commit.active * crate::storage::maintenance::lifecycle::controls::SLOT_BYTES;
        let slot = &self.images.as_slice()
            [begin..begin + crate::storage::maintenance::lifecycle::controls::SLOT_BYTES];
        let len = u64::from_le_bytes(slot[48..56].try_into().ok()?) as usize;
        slot.get(56..56 + len)
    }
}

/// Compatibility value API; shipping stream callers retain the charged owner.
#[inline(never)]
pub(crate) fn prepare_private_metadata(
    target: &MaintenanceTarget,
    origin: &RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<PreparedPrivateMetadata, AdmissionError> {
    prepare_private_metadata_boxed(target, origin, memory).map(MemoryBox::into_inner)
}

// Isolate fallible by-value constructors from the retained metadata frame.
#[inline(never)]
fn private_metadata_binding(
    memory: &CleanupMemory,
    target: &MaintenanceTarget,
) -> Result<MemoryBox<BoundConfiguration>, AdmissionError> {
    let binding = project_binding(target, memory).map_err(projection)?;
    MemoryBox::new(binding, memory).map_err(AdmissionError::Resource)
}
#[inline(never)]
fn private_metadata_scratch(
    memory: &CleanupMemory,
) -> Result<MemoryBox<FixedControlScratch>, AdmissionError> {
    let scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(AdmissionError::Resource)?,
    )?;
    MemoryBox::new(scratch, memory).map_err(AdmissionError::Resource)
}
#[inline(never)]
fn private_metadata_epoch(
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
) -> Result<MemoryBox<PreparedEpoch>, AdmissionError> {
    let epoch = PreparedEpoch::prepare_local(domain, memory, read, scratch)?;
    MemoryBox::new(epoch, memory).map_err(AdmissionError::Resource)
}

#[inline(never)]
pub(crate) fn prepare_private_metadata_boxed(
    target: &MaintenanceTarget,
    origin: &RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedPrivateMetadata>, AdmissionError> {
    use crate::storage::maintenance::lifecycle::controls as c;
    let binding = private_metadata_binding(memory, target)?;
    let floor = memory
        .reserve(256 * 1024 + std::mem::size_of::<PreparedPrivateMetadata>())
        .map_err(AdmissionError::Resource)?;
    let domain = if let Some(pair) = &binding.direct {
        ReferenceDomain::direct(&DirectLayout::new(&pair.database, &pair.manifest))
    } else {
        ReferenceDomain::managed(&ManagedLayout::new(&binding.storage))
    }
    .map_err(|_| invalid(Problem::InvalidRecord))?;
    let mut scratch = private_metadata_scratch(memory)?;
    let mut read = memory
        .reserve(4096)
        .map_err(AdmissionError::Resource)?
        .bytes(4096)
        .map_err(AdmissionError::Resource)?;
    let epoch = private_metadata_epoch(&domain, memory, &mut read, &mut scratch)?;
    let facts = epoch.root_facts();
    if facts
        != (
            origin.root,
            origin.coordination,
            origin.incarnation,
            origin.cohort,
        )
    {
        return Err(invalid(Problem::Changed));
    }
    let path = domain.artifact_root();
    let root = Entry::prepare(path.to_owned(), Kind::Directory, false, &mut scratch)?;
    let root_use = Entry::prepare(path.join(".use.lock"), Kind::File, false, &mut scratch)?;
    let cohort = Entry::prepare(
        path.join(".use-cohort.json"),
        Kind::File,
        false,
        &mut scratch,
    )?;
    let binding_entry = Entry::prepare(
        path.join(".publication.binding"),
        Kind::File,
        false,
        &mut scratch,
    )?;
    if binding_entry.stamp.unwrap().identity() != origin.publication_binding {
        return Err(invalid(Problem::Changed));
    }
    let mut file = open_fixed_control(&binding_entry.path, Kind::File, false, &mut scratch)?;
    let len = crate::storage::locks::read_fixed_control(
        &mut file,
        &binding_entry.stamp.unwrap(),
        &mut read,
    )?;
    let publisher = c::PublisherBinding::decode(&read.as_slice()[..len])
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    if (
        publisher.root,
        publisher.coordination,
        publisher.incarnation,
    ) != (origin.root, origin.coordination, origin.incarnation)
    {
        return Err(invalid(Problem::Changed));
    }
    let selector = Entry::prepare(
        path.join(".publication.selector"),
        Kind::File,
        false,
        &mut scratch,
    )?;
    let data = [
        Entry::prepare(
            path.join(".publication.data0"),
            Kind::File,
            false,
            &mut scratch,
        )?,
        Entry::prepare(
            path.join(".publication.data1"),
            Kind::File,
            false,
            &mut scratch,
        )?,
    ];
    let data_files = [
        open_fixed_control(&data[0].path, Kind::File, true, &mut scratch)?,
        open_fixed_control(&data[1].path, Kind::File, true, &mut scratch)?,
    ];
    if selector.stamp.unwrap().identity() != publisher.selector
        || data[0].stamp.unwrap().identity() != publisher.data[0]
        || data[1].stamp.unwrap().identity() != publisher.data[1]
    {
        return Err(invalid(Problem::Changed));
    }
    let total = 2 * c::SLOT_BYTES + c::SELECTOR_BYTES;
    let mut images = memory
        .reserve(total)
        .map_err(AdmissionError::Resource)?
        .bytes(total)
        .map_err(AdmissionError::Resource)?;
    for index in 0..2 {
        data[index].stamp.unwrap().recheck(&data_files[index])?;
        if data[index].stamp.unwrap().len() != c::SLOT_BYTES as u64 {
            return Err(invalid(Problem::InvalidRecord));
        }
        crate::storage::locks::read_fixed_range(
            &data_files[index],
            0,
            &mut images.as_mut_slice()[index * c::SLOT_BYTES..(index + 1) * c::SLOT_BYTES],
        )?;
        data[index].stamp.unwrap().recheck(&data_files[index])?;
    }
    let selector_file = open_fixed_control(&selector.path, Kind::File, false, &mut scratch)?;
    if selector.stamp.unwrap().len() != c::SELECTOR_BYTES as u64 {
        return Err(invalid(Problem::InvalidRecord));
    }
    crate::storage::locks::read_fixed_range(
        &selector_file,
        0,
        &mut images.as_mut_slice()[2 * c::SLOT_BYTES..],
    )?;
    selector.stamp.unwrap().recheck(&selector_file)?;
    let slots = [
        c::decode_slot(&images.as_slice()[..c::SLOT_BYTES], &origin.incarnation).ok(),
        c::decode_slot(
            &images.as_slice()[c::SLOT_BYTES..2 * c::SLOT_BYTES],
            &origin.incarnation,
        )
        .ok(),
    ];
    let selector_bytes = &images.as_slice()[2 * c::SLOT_BYTES..];
    let committed = c::decode_commit(&selector_bytes[..c::COMMIT_BYTES], &origin.incarnation).ok();
    let intent = c::decode_intent(&selector_bytes[c::COMMIT_BYTES..], &origin.incarnation).ok();
    let recovery = c::recovery_step(committed, intent, slots);
    if recovery == c::RecoveryStep::Unknown {
        return Err(invalid(Problem::InvalidRecord));
    }
    let stream = Entry::prepare(
        path.join(".publication.stream"),
        Kind::File,
        false,
        &mut scratch,
    )?;
    if Some(stream.stamp.unwrap().identity()) != publisher.stream {
        return Err(invalid(Problem::Changed));
    }
    let stream_file = open_fixed_control(&stream.path, Kind::File, true, &mut scratch)?;
    stream.stamp.unwrap().recheck(&stream_file)?;
    MemoryBox::new(
        PreparedPrivateMetadata {
            origin: *origin,
            coordination_header: crate::storage::locks::encode_coordination_incarnation(
                origin.incarnation,
            ),
            root,
            root_use,
            cohort,
            binding: binding_entry,
            selector,
            data,
            data_files,
            stream,
            stream_file,
            images,
            read,
            scratch,
            committed,
            recovery,
            _epoch: epoch,
            _binding: binding,
            _floor: floor,
        },
        memory,
    )
    .map_err(AdmissionError::Resource)
}

/// Only the prebound metadata stream/slots are reachable through this facade.
/// No payload directory/path/handle or destination writer authority is exposed.
pub(crate) struct PrivateMetadataMutation<'a> {
    origin: RootOriginBinding,
    selector: &'a FixedLockedFile,
    data: [&'a std::fs::File; 2],
    stream: &'a std::fs::File,
    stream_len: u64,
    read: &'a mut [u8],
    committed: Option<crate::storage::maintenance::lifecycle::controls::CommitFact>,
    remaining_effects: usize,
    usable: bool,
    recovery_pending: bool,
}
impl PrivateMetadataMutation<'_> {
    fn spend(&mut self, count: usize) -> Result<(), AdmissionError> {
        self.remaining_effects =
            self.remaining_effects
                .checked_sub(count)
                .ok_or(AdmissionError::Grant(
                    crate::storage::maintenance::collection::budget::GrantExhausted::Entries,
                ))?;
        Ok(())
    }
    fn range(
        &mut self,
        file: &std::fs::File,
        offset: u64,
        bytes: &[u8],
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        if bytes.len() > self.read.len() {
            return Err(invalid(Problem::BufferTooSmall));
        }
        grant.check_time()?;
        crate::storage::locks::write_fixed_range(file, offset, bytes, grant)?;
        #[cfg(test)]
        METADATA_WRITE_CUT.with(|cut| {
            let mut cut = cut.borrow_mut();
            if let Some(remaining) = cut.as_mut() {
                *remaining -= 1;
                if *remaining == 0 {
                    *cut = None;
                    panic!("fixture durable metadata write cut");
                }
            }
        });
        grant.check_time()?;
        crate::storage::locks::read_fixed_range(file, offset, &mut self.read[..bytes.len()])?;
        if self.read[..bytes.len()] != *bytes {
            return Err(invalid(Problem::Changed));
        }
        grant.check_time()?;
        Ok(())
    }
    /// Exact bounded inert append. A durable S3 AppendIntent must already bind
    /// these bytes/offset/sourceE/G. Partial own prefixes can be rewritten only
    /// when they match; unknown tails are retained, never truncated/adopted.
    pub(crate) fn append_frame(
        &mut self,
        offset: u64,
        bytes: &[u8],
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        if !self.usable || bytes.is_empty() || bytes.len() > 4096 || bytes.len() > self.read.len() {
            return Err(invalid(Problem::BufferTooSmall));
        }
        let end = offset
            .checked_add(bytes.len() as u64)
            .ok_or_else(|| invalid(Problem::InvalidRecord))?;
        if self.stream_len < offset || self.stream_len > end {
            return Err(invalid(Problem::Changed));
        }
        let partial = (self.stream_len - offset) as usize;
        self.spend(if partial == 0 { 2 } else { 3 })?;
        if partial > 0 {
            grant.check_time()?;
            crate::storage::locks::read_fixed_range(
                self.stream,
                offset,
                &mut self.read[..partial],
            )?;
            if self.read[..partial] != bytes[..partial] {
                return Err(invalid(Problem::Changed));
            }
        }
        self.usable = false;
        let stream = self.stream;
        self.range(stream, offset, bytes, grant)?;
        if stream.metadata()?.len() != end {
            return Err(invalid(Problem::Changed));
        }
        self.stream_len = end;
        self.usable = true;
        Ok(())
    }
}

pub(crate) fn with_private_metadata(
    prepared: &mut PreparedPrivateMetadata,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut impl FnMut(
        &mut PrivateMetadataMutation<'_>,
        &mut MutationGrant,
    ) -> Result<(), AdmissionError>,
) -> Result<(), AdmissionError> {
    with_private_metadata_inner(prepared, None, None, grant, effect_entries, false, apply)
}
/// Composition-only entry point: caller is inside an actual scoped-role
/// callback and included these effects in that role's atomic reservation.
/// Fixed existing-only metadata admission observations still spend previously
/// UNRESERVED entries. No canonical writer/state/reference admission is nested.
pub(crate) fn with_reserved_private_metadata(
    prepared: &mut PreparedPrivateMetadata,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut impl FnMut(
        &mut PrivateMetadataMutation<'_>,
        &mut MutationGrant,
    ) -> Result<(), AdmissionError>,
) -> Result<(), AdmissionError> {
    with_private_metadata_inner(prepared, None, None, grant, effect_entries, true, apply)
}
/// Compose with an already held actual Exclusive artifact-root lease. No
/// reference/writer admission is repeated and no namespace marker substitutes
/// for the borrowed kernel guard. Effects belong to the outer reservation.
pub(crate) fn with_reserved_private_metadata_owned_root(
    prepared: &mut PreparedPrivateMetadata,
    root_use: &FixedLockedFile,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut impl FnMut(
        &mut PrivateMetadataMutation<'_>,
        &mut MutationGrant,
    ) -> Result<(), AdmissionError>,
) -> Result<(), AdmissionError> {
    with_private_metadata_inner(
        prepared,
        Some(root_use),
        None,
        grant,
        effect_entries,
        true,
        apply,
    )
}
/// Compose only inside an actual canonical callback. Borrow both real
/// Exclusive guards, keeping all metadata identity/image/stream checks while
/// avoiding self-contention on the already held root and selector locks.
pub(crate) fn with_reserved_canonical_private_metadata(
    prepared: &mut PreparedPrivateMetadata,
    authority: &CanonicalMutation<'_>,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut impl FnMut(
        &mut PrivateMetadataMutation<'_>,
        &mut MutationGrant,
    ) -> Result<(), AdmissionError>,
) -> Result<(), AdmissionError> {
    if prepared.origin != authority.origin {
        return Err(invalid(Problem::Changed));
    }
    with_private_metadata_inner(
        prepared,
        Some(authority.root_use),
        Some(authority.selector),
        grant,
        effect_entries,
        true,
        apply,
    )
}
fn with_private_metadata_inner(
    prepared: &mut PreparedPrivateMetadata,
    borrowed_root: Option<&FixedLockedFile>,
    borrowed_selector: Option<&FixedLockedFile>,
    grant: &mut MutationGrant,
    effect_entries: usize,
    already_reserved: bool,
    apply: &mut impl FnMut(
        &mut PrivateMetadataMutation<'_>,
        &mut MutationGrant,
    ) -> Result<(), AdmissionError>,
) -> Result<(), AdmissionError> {
    grant.check()?;
    let acquired_root = if borrowed_root.is_none() {
        grant.take_entry()?;
        let root_file = open_fixed_control(
            &prepared.root_use.path,
            Kind::File,
            false,
            &mut prepared.scratch,
        )?;
        Some(
            FixedLockedFile::try_lock(root_file, LockMode::Shared)?
                .ok_or_else(|| invalid(Problem::Busy))?,
        )
    } else {
        None
    };
    let root_use = borrowed_root
        .or(acquired_root.as_ref())
        .ok_or_else(|| invalid(Problem::Busy))?;
    if borrowed_root.is_some() && root_use.mode() != LockMode::Exclusive {
        return Err(invalid(Problem::Busy));
    }
    prepared
        .root_use
        .stamp
        .ok_or_else(|| invalid(Problem::InvalidRecord))?
        .recheck(root_use.file())?;
    if !root_use.matches_fixed_header(&prepared.coordination_header)? {
        return Err(invalid(Problem::Changed));
    }
    let acquired_selector = if borrowed_selector.is_none() {
        Some(prepared.selector.lock(&mut prepared.scratch, grant)?)
    } else {
        None
    };
    let selector = borrowed_selector
        .or(acquired_selector.as_ref())
        .ok_or_else(|| invalid(Problem::Busy))?;
    let selector_stamp = prepared
        .selector
        .stamp
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    if !selector.matches_fixed_current(&selector_stamp, LockMode::Exclusive)? {
        return Err(invalid(Problem::Changed));
    }
    selector_stamp.recheck(selector.file())?;
    for entry in [
        &prepared.root,
        &prepared.root_use,
        &prepared.cohort,
        &prepared.binding,
        &prepared.selector,
        &prepared.data[0],
        &prepared.data[1],
        &prepared.stream,
    ] {
        entry.check(&mut prepared.scratch, grant)?;
    }
    for index in 0..2 {
        prepared.data[index]
            .stamp
            .unwrap()
            .recheck(&prepared.data_files[index])?;
        grant.take_entry()?;
        let begin = index * crate::storage::maintenance::lifecycle::controls::SLOT_BYTES;
        let len = crate::storage::maintenance::lifecycle::controls::SLOT_BYTES;
        crate::storage::locks::read_fixed_range(
            &prepared.data_files[index],
            0,
            &mut prepared.read.as_mut_slice()[..len],
        )?;
        if prepared.read.as_slice()[..len] != prepared.images.as_slice()[begin..begin + len] {
            return Err(invalid(Problem::Changed));
        }
    }
    let len = crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES;
    grant.take_entry()?;
    crate::storage::locks::read_fixed_range(
        selector.file(),
        0,
        &mut prepared.read.as_mut_slice()[..len],
    )?;
    if prepared.read.as_slice()[..len]
        != prepared.images.as_slice()
            [2 * crate::storage::maintenance::lifecycle::controls::SLOT_BYTES..]
    {
        return Err(invalid(Problem::Changed));
    }
    prepared
        .stream
        .stamp
        .unwrap()
        .recheck(&prepared.stream_file)?;
    if !already_reserved {
        grant.take_entries(effect_entries)?;
    }
    {
        let mut mutation = PrivateMetadataMutation {
            origin: prepared.origin,
            selector,
            data: [&prepared.data_files[0], &prepared.data_files[1]],
            stream: &prepared.stream_file,
            stream_len: prepared.stream.stamp.unwrap().len(),
            read: prepared.read.as_mut_slice(),
            committed: prepared.committed,
            remaining_effects: effect_entries,
            usable: true,
            recovery_pending: !matches!(
                prepared.recovery,
                crate::storage::maintenance::lifecycle::controls::RecoveryStep::Committed(_)
            ),
        };
        apply(&mut mutation, grant)?;
        grant.check_time()?;
    }
    drop(acquired_selector);
    drop(acquired_root);
    Ok(())
}

pub(crate) struct PreparedControlUpdate {
    incarnation: [u8; 32],
    before: Option<crate::storage::maintenance::lifecycle::controls::CommitFact>,
    next: crate::storage::maintenance::lifecycle::controls::CommitFact,
    images: ReservedBytes,
    effects: usize,
    recovery: bool,
}
impl PreparedControlUpdate {
    pub(crate) fn effects(&self) -> usize {
        self.effects
    }
    #[cfg(test)]
    pub(crate) fn next(&self) -> crate::storage::maintenance::lifecycle::controls::CommitFact {
        self.next
    }
}
pub(crate) fn prepare_metadata_control(
    origin: &RootOriginBinding,
    before: crate::storage::maintenance::lifecycle::controls::CommitFact,
    payload: &[u8],
    memory: &CleanupMemory,
) -> Result<PreparedControlUpdate, AdmissionError> {
    use crate::storage::maintenance::lifecycle::controls as c;
    let size = c::SLOT_BYTES + c::INTENT_BYTES + c::COMMIT_BYTES;
    let mut images = memory
        .reserve(size + std::mem::size_of::<PreparedControlUpdate>())
        .map_err(AdmissionError::Resource)?
        .bytes(size)
        .map_err(AdmissionError::Resource)?;
    let (slot, rest) = images.as_mut_slice().split_at_mut(c::SLOT_BYTES);
    let (intent, commit) = rest.split_at_mut(c::INTENT_BYTES);
    let generation = before
        .generation
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::EpochExhausted))?;
    let fact = c::encode_slot(slot, &origin.incarnation, generation, payload)
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    let intended = c::encode_intent(intent, &origin.incarnation, before, slot)
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    let next = c::CommitFact {
        generation,
        active: intended.target,
        slot_digest: fact.digest,
    };
    c::encode_commit(commit, &origin.incarnation, next)
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    Ok(PreparedControlUpdate {
        incarnation: origin.incarnation,
        before: Some(before),
        next,
        images,
        effects: 6,
        recovery: false,
    })
}
pub(crate) fn prepare_metadata_recovery(
    prepared: &PreparedPrivateMetadata,
    memory: &CleanupMemory,
) -> Result<Option<PreparedControlUpdate>, AdmissionError> {
    use crate::storage::maintenance::lifecycle::controls as c;
    let (intent, effects) = match prepared.recovery {
        c::RecoveryStep::Committed(_) => return Ok(None),
        c::RecoveryStep::RewriteIntendedSlot(intent) => (intent, 4),
        c::RecoveryStep::CommitIntendedSlot(intent) => (intent, 2),
        c::RecoveryStep::Unknown => return Err(invalid(Problem::InvalidRecord)),
    };
    let size = c::SLOT_BYTES + c::INTENT_BYTES + c::COMMIT_BYTES;
    let mut images = memory
        .reserve(size + std::mem::size_of::<PreparedControlUpdate>())
        .map_err(AdmissionError::Resource)?
        .bytes(size)
        .map_err(AdmissionError::Resource)?;
    let source = &prepared.images.as_slice()[2 * c::SLOT_BYTES + c::COMMIT_BYTES..];
    let (slot, rest) = images.as_mut_slice().split_at_mut(c::SLOT_BYTES);
    let (intent_bytes, commit) = rest.split_at_mut(c::INTENT_BYTES);
    slot.copy_from_slice(&source[96..96 + c::SLOT_BYTES]);
    intent_bytes.copy_from_slice(source);
    let next = c::CommitFact {
        generation: intent.after,
        active: intent.target,
        slot_digest: intent.slot_digest,
    };
    c::encode_commit(commit, &prepared.origin.incarnation, next)
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    Ok(Some(PreparedControlUpdate {
        incarnation: prepared.origin.incarnation,
        before: prepared.committed,
        next,
        images,
        effects,
        recovery: true,
    }))
}
impl PrivateMetadataMutation<'_> {
    pub(crate) fn publish_control(
        &mut self,
        update: &PreparedControlUpdate,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        use crate::storage::maintenance::lifecycle::controls as c;
        if !self.usable
            || self.recovery_pending != update.recovery
            || self.origin.incarnation != update.incarnation
            || self.committed != update.before
        {
            return Err(invalid(Problem::Changed));
        }
        self.spend(update.effects)?;
        self.usable = false;
        let selector = self.selector.file();
        let data = self.data[update.next.active];
        let (slot, rest) = update.images.as_slice().split_at(c::SLOT_BYTES);
        let (intent, commit) = rest.split_at(c::INTENT_BYTES);
        if !update.recovery {
            self.range(selector, c::COMMIT_BYTES as u64, intent, grant)?;
        }
        if update.effects >= 4 {
            self.range(data, 0, slot, grant)?;
        }
        self.range(selector, 0, commit, grant)?;
        self.committed = Some(update.next);
        self.recovery_pending = false;
        self.usable = true;
        Ok(())
    }
}

impl PrivateMetadataMutation<'_> {
    /// S3 must first durably publish its verified RESET_INTENT after Done and
    /// verify the complete old prefix offslot. Only this same bound metadata
    /// stream can be truncated; no payload/namespace handle is available.
    pub(crate) fn reset_stream(
        &mut self,
        expected_len: u64,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        if !self.usable || self.recovery_pending || self.stream_len != expected_len {
            return Err(invalid(Problem::Changed));
        }
        self.spend(2)?;
        self.usable = false;
        grant.check_time()?;
        self.stream.set_len(0)?;
        grant.check_time()?;
        self.stream.sync_all()?;
        grant.check_time()?;
        if self.stream.metadata()?.len() != 0 {
            return Err(invalid(Problem::Changed));
        }
        self.stream_len = 0;
        self.usable = true;
        Ok(())
    }
}

#[cfg(test)]
thread_local! {pub(crate) static METADATA_WRITE_CUT:std::cell::RefCell<Option<usize>>=const {std::cell::RefCell::new(None)};}

/// Global invalidation component for independently proven scoped roles. It
/// grants NO generation/workspace/payload ownership itself. The role module
/// retains its actual fixed local leases and immutable retirement/source proof.
pub(crate) struct PreparedScopedInvalidation {
    epoch: PreparedEpoch,
    read: ReservedBytes,
    scratch: FixedControlScratch,
}
impl PreparedScopedInvalidation {
    pub(crate) fn root_facts(
        &self,
    ) -> (
        crate::storage::locks::FileIdentity,
        crate::storage::locks::FileIdentity,
        [u8; 32],
        crate::storage::locks::FileIdentity,
    ) {
        self.epoch.root_facts()
    }
}
pub(crate) fn prepare_scoped_invalidation(
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<PreparedScopedInvalidation, AdmissionError> {
    let mut scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(AdmissionError::Resource)?,
    )?;
    let mut read = memory
        .reserve(2048)
        .map_err(AdmissionError::Resource)?
        .bytes(2048)
        .map_err(AdmissionError::Resource)?;
    let epoch = PreparedEpoch::prepare_local(domain, memory, &mut read, &mut scratch)?;
    Ok(PreparedScopedInvalidation {
        epoch,
        read,
        scratch,
    })
}
pub(crate) fn with_scoped_reference_invalidation(
    prepared: &mut PreparedScopedInvalidation,
    grant: &mut MutationGrant,
    effect_entries: usize,
    validate: &mut impl FnMut(
        &mut FixedControlScratch,
        &mut MutationGrant,
    ) -> Result<(), AdmissionError>,
    apply: &mut impl FnMut(EpochAdvance, &mut MutationGrant) -> Result<(), AdmissionError>,
) -> Result<EpochAdvance, AdmissionError> {
    prepared.epoch.with_local_validated(
        &mut prepared.read,
        &mut prepared.scratch,
        grant,
        effect_entries,
        validate,
        apply,
    )
}

/// Existing actual Exclusive root ownership is borrowed, never reacquired or
/// replaced by a marker. Error/unwind leaves the caller's real lease intact.
pub(crate) fn with_scoped_reference_invalidation_owned_root(
    prepared: &mut PreparedScopedInvalidation,
    root_use: &FixedLockedFile,
    grant: &mut MutationGrant,
    effect_entries: usize,
    validate: &mut impl FnMut(
        &mut FixedControlScratch,
        &mut MutationGrant,
    ) -> Result<(), AdmissionError>,
    apply: &mut impl FnMut(EpochAdvance, &mut MutationGrant) -> Result<(), AdmissionError>,
) -> Result<EpochAdvance, AdmissionError> {
    prepared.epoch.with_local_validated_owned_root(
        Some(root_use),
        &mut prepared.read,
        &mut prepared.scratch,
        grant,
        effect_entries,
        validate,
        apply,
    )
}

impl PreparedPrivateMetadata {
    /// Offslot bounded advisory read of this exact captured metadata stream.
    /// Callers reprepare after any write; no path/handle/authority is exported.
    pub(crate) fn read_stream_exact(
        &self,
        offset: u64,
        out: &mut [u8],
    ) -> Result<(), AdmissionError> {
        if out.len() > 4096
            || offset
                .checked_add(out.len() as u64)
                .is_none_or(|end| end > self.stream.stamp.unwrap().len())
        {
            return Err(invalid(Problem::InvalidRecord));
        }
        let stamp = self
            .stream
            .stamp
            .ok_or_else(|| invalid(Problem::InvalidRecord))?;
        stamp.recheck(&self.stream_file)?;
        crate::storage::locks::read_fixed_range(&self.stream_file, offset, out)?;
        stamp.recheck(&self.stream_file)
    }
}
