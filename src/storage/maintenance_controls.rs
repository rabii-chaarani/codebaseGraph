//! Fixed prebound control records. Codecs produce facts, never ownership.
//! Commit and Intent occupy independent checksum/write regions; Intent retains
//! the complete next slot bytes so recovery never guesses from highest version.
use sha2::{Digest, Sha256};

mod binding;
mod creation;
mod publication;
mod records;
mod workspace;

pub(crate) use binding::PublisherBinding;
pub(super) use creation::initialize_creation_controls;
pub(crate) use creation::{initialize_publication_controls, PublicationFactoryScratch};

use publication::read_exact_image;
pub(super) use publication::try_begin_publication;
pub(crate) use publication::{
    try_begin_root_publication, PrimaryPublicationScratch, RootPublicationLease,
};
pub(crate) use records::commit::{decode_commit, encode_commit};
pub(crate) use records::intent::{decode_intent, encode_intent};
pub(crate) use records::recovery_step;
pub(crate) use records::slot::{decode_slot, encode_slot};
use workspace::binding::WorkspaceBinding;
use workspace::control::WorkspaceMetadataCreator;
pub(crate) use workspace::control::{WorkspaceControl, WorkspaceDisposition, WorkspacePhase};
use workspace::directory::WorkspaceDirectoryIncarnation;
use workspace::metadata::{validate_metadata_creators, workspace_metadata_seal};
pub(crate) use workspace::output::binding::WorkspaceOutputBinding;
pub(crate) use workspace::output::completed::WorkspaceCompletedOutput;
pub(crate) use workspace::output::file::WorkspaceOutputFile;
use workspace::output::lease::WorkspaceOutputLease;
pub(crate) use workspace::output::name::workspace_origin_name;
use workspace::output::origin::create_workspace_origin;
pub(crate) use workspace::output::origin::WorkspaceOriginFile;
pub(crate) use workspace::registration::WorkspaceRegistration;
pub(crate) use workspace::startup::WorkspaceStartupBinding;
pub(crate) use workspace::terminal::{prepare_terminal_workspace_boxed, with_terminal_workspace};

pub(crate) const PAYLOAD_BYTES: usize = 2048;
pub(crate) const SLOT_BYTES: usize = 56 + PAYLOAD_BYTES + 32;
pub(crate) const COMMIT_BYTES: usize = 128;
pub(crate) const INTENT_BYTES: usize = 96 + SLOT_BYTES + 32;
pub(crate) const SELECTOR_BYTES: usize = COMMIT_BYTES + INTENT_BYTES;
const SLOT_MAGIC: &[u8; 8] = b"CGSLOT01";
const COMMIT_MAGIC: &[u8; 8] = b"CGCOMM01";
const INTENT_MAGIC: &[u8; 8] = b"CGINTN01";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ControlFailure {
    Size,
    Version,
    Checksum,
    Incarnation,
    Sequence,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SlotFact {
    pub(crate) generation: u64,
    pub(crate) payload_len: usize,
    pub(crate) digest: [u8; 32],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CommitFact {
    pub(crate) generation: u64,
    pub(crate) active: usize,
    pub(crate) slot_digest: [u8; 32],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IntentFact {
    pub(crate) before: u64,
    pub(crate) after: u64,
    pub(crate) target: usize,
    pub(crate) slot_digest: [u8; 32],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecoveryStep {
    Committed(CommitFact),
    RewriteIntendedSlot(IntentFact),
    CommitIntendedSlot(IntentFact),
    Unknown,
}
fn number(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("fixed codec field"))
}
fn finish(bytes: &mut [u8]) {
    let end = bytes.len() - 32;
    let digest = Sha256::digest(&bytes[..end]);
    bytes[end..].copy_from_slice(&digest);
}
#[cfg(test)]
mod tests;

pub(crate) const BINDING_BYTES: usize = 512;
pub(crate) const DATA_NAMES: [&[u8]; 2] = [b".publication.data0", b".publication.data1"];
pub(crate) const SELECTOR_NAME: &[u8] = b".publication.selector";
pub(crate) const STREAM_NAME: &[u8] = b".publication.stream";
pub(crate) const BINDING_NAME: &[u8] = b".publication.binding";
fn identity_into(bytes: &mut [u8], identity: super::locks::FileIdentity) {
    let (volume, index) = identity.fixed_words();
    bytes[..8].copy_from_slice(&volume.to_le_bytes());
    bytes[8..16].copy_from_slice(&index.to_le_bytes());
}
fn identity_from(bytes: &[u8]) -> super::locks::FileIdentity {
    super::locks::FileIdentity::from_fixed_words(number(&bytes[..8]), number(&bytes[8..16]))
}
#[cfg(test)]
#[path = "maintenance_controls/tests/factory_codec_tests.rs"]
mod factory_codec_tests;

#[cfg(test)]
#[path = "maintenance_controls/tests/workspace_records.rs"]
mod workspace_record_tests;

fn invalid_control_io() -> std::io::Error {
    std::io::ErrorKind::InvalidData.into()
}

const ROOT_METADATA_NAMES: [&[u8]; 3] = [
    b"journal.json",
    b"cleanup-barrier.json",
    b".reference-scope.json",
];
const WORKSPACE_SCOPE_NAME: &[u8] = b".workspace.binding";
const WORKSPACE_DOMAIN_NAME: &[u8] = b".workspace.domain.json";
#[derive(serde::Serialize, serde::Deserialize)]
struct WorkspaceParentRecord {
    root: std::path::PathBuf,
    scope: WorkspaceBinding,
    scope_file: super::locks::FileIdentity,
}
/// Advisory local workspace seal. Bulk candidate/reference work remains with
/// the caller; this value owns only fixed controls and pre-reserved paths.
pub(crate) struct PreparedTerminalWorkspace {
    frame: TerminalScopeFrame,
    barrier: Option<TerminalScopeFrame>,
    gate: std::path::PathBuf,
    gate_stamp: super::locks::FixedFileStamp,
    epoch: super::maintenance_admission::PreparedScopedInvalidation,
    scratch: super::locks::FixedControlScratch,
    _memory: super::maintenance_budget::MemoryReservation,
}
struct TerminalScopeFrame {
    root: std::path::PathBuf,
    parent: std::path::PathBuf,
    scope: WorkspaceBinding,
    control: WorkspaceControl,
    paths: [std::path::PathBuf; 11],
    stamps: [Option<super::locks::FixedFileStamp>; 11],
    barrier_directory: Option<TerminalBarrierDirectory>,
    _pin: std::fs::File,
}
// A sealed registry may already have disappeared. Bind that absence to the
// actual containing directory so a newly appeared registry cannot be ignored.
// Fixed inline protocol/lease state: boxing would add a separately accounted allocation.
#[allow(clippy::large_enum_variant)]
enum TerminalBarrierDirectory {
    Present {
        path: std::path::PathBuf,
        identity: super::locks::FileIdentity,
        _pin: std::fs::File,
    },
    Absent {
        parent: std::path::PathBuf,
        identity: super::locks::FileIdentity,
        name: [u8; 255],
        name_len: u8,
        _pin: std::fs::File,
    },
}
fn terminal_invalid() -> super::locks::FixedControlError {
    super::locks::FixedControlError::Invalid(super::locks::FixedControlProblem::InvalidRecord)
}
#[cfg(test)]
fn trace_terminal_preparation(stage: &str, error: &super::locks::FixedControlError) {
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("cleanup terminal preparation {stage}: {error:?}");
    }
}
fn terminal_io(error: crate::error::NativeError) -> super::locks::FixedControlError {
    match error {
        crate::error::NativeError::Io(error) => error.into(),
        _ => terminal_invalid(),
    }
}
impl TerminalScopeFrame {
    fn prepare(
        root: &std::path::Path,
        scratch: &mut super::locks::FixedControlScratch,
    ) -> Result<Self, super::locks::FixedControlError> {
        use super::locks::{open_fixed_control, FixedControlKind as K, FixedFileStamp};
        let names = [
            ".workspace.binding",
            "lease.lock",
            ".workspace-writers.lock",
            ".publication.binding",
            ".publication.selector",
            ".publication.data0",
            ".publication.data1",
            "cleanup-barrier.json",
            "journal.json",
            ".workspace.domain.json",
            ".workspace.parent.json",
        ];
        let paths = names.map(|name| root.join(name));
        let mut stamps = [None; 11];
        for (index, path) in paths.iter().enumerate() {
            match open_fixed_control(path, K::File, false, scratch) {
                Ok(file) => stamps[index] = Some(FixedFileStamp::capture(&file, K::File)?),
                Err(super::locks::FixedControlError::Io(error))
                    if matches!(index, 7 | 8 | 10)
                        && error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        let scope_file = open_fixed_control(&paths[0], K::File, false, scratch)?;
        let scope = WorkspaceBinding::decode(&read_exact_image::<512>(&scope_file)?)
            .map_err(|_| terminal_invalid())?;
        let directory = super::locks::RootedDirectory::open_readonly_root(root, scope.root)?;
        if scope.parent_record != stamps[10].map(|stamp| stamp.identity()) {
            #[cfg(test)]
            trace_terminal_preparation("parent_record", &terminal_invalid());
            return Err(terminal_invalid());
        }
        let barrier_directory = if stamps[7].is_some() {
            let file = open_fixed_control(&paths[7], K::File, false, scratch)?;
            if file.metadata()?.len() > 131072 {
                #[cfg(test)]
                trace_terminal_preparation("barrier_size", &terminal_invalid());
                return Err(terminal_invalid());
            }
            let path: std::path::PathBuf =
                serde_json::from_reader(file).map_err(|_| terminal_invalid())?;
            if !path.is_absolute() || path == root {
                #[cfg(test)]
                trace_terminal_preparation("barrier_path", &terminal_invalid());
                return Err(terminal_invalid());
            }
            match open_fixed_control(&path, K::Directory, false, scratch) {
                Ok(pin) => Some(TerminalBarrierDirectory::Present {
                    identity: FixedFileStamp::capture(&pin, K::Directory)?.identity(),
                    path,
                    _pin: pin,
                }),
                Err(super::locks::FixedControlError::Io(error))
                    if error.kind() == std::io::ErrorKind::NotFound =>
                {
                    let parent = path.parent().ok_or_else(terminal_invalid)?;
                    let basename = path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .ok_or_else(terminal_invalid)?
                        .as_bytes();
                    if basename.is_empty() || basename.len() > 255 {
                        return Err(terminal_invalid());
                    }
                    let pin = open_fixed_control(parent, K::Directory, false, scratch)?;
                    let identity = FixedFileStamp::capture(&pin, K::Directory)?.identity();
                    let directory =
                        super::locks::RootedDirectory::open_readonly_root(parent, identity)?;
                    match directory.open_directory_readonly(basename) {
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                        Err(error) => return Err(error.into()),
                        Ok(_) => return Err(terminal_invalid()),
                    }
                    let mut name = [0; 255];
                    name[..basename.len()].copy_from_slice(basename);
                    Some(TerminalBarrierDirectory::Absent {
                        parent: parent.to_owned(),
                        identity,
                        name,
                        name_len: basename.len() as u8,
                        _pin: pin,
                    })
                }
                Err(error) => return Err(error),
            }
        } else {
            None
        };
        if stamps[1].unwrap().identity() != scope.owner
            || stamps[2].unwrap().identity() != scope.writers
            || stamps[3].unwrap().identity() != scope.publication_binding
        {
            #[cfg(test)]
            trace_terminal_preparation("scope_control_ids", &terminal_invalid());
            return Err(terminal_invalid());
        }
        for index in [1, 2] {
            let file = open_fixed_control(&paths[index], K::File, false, scratch)?;
            if super::locks::read_coordination_incarnation(&file).map_err(terminal_io)?
                != Some(scope.nonce)
            {
                #[cfg(test)]
                trace_terminal_preparation("scope_coordination", &terminal_invalid());
                return Err(terminal_invalid());
            }
        }
        let parent = root.parent().ok_or_else(terminal_invalid)?;
        if super::locks::path_identity(parent).map_err(terminal_io)? != scope.registry {
            #[cfg(test)]
            trace_terminal_preparation("registry_parent", &terminal_invalid());
            return Err(terminal_invalid());
        }
        let binding_file = open_fixed_control(&paths[3], K::File, false, scratch)?;
        let binding = PublisherBinding::decode(&read_exact_image::<512>(&binding_file)?)
            .map_err(|_| terminal_invalid())?;
        if binding.root != scope.root
            || binding.coordination != scope.owner
            || binding.incarnation != scope.nonce
            || binding.selector != stamps[4].unwrap().identity()
            || binding.data != [stamps[5].unwrap().identity(), stamps[6].unwrap().identity()]
        {
            #[cfg(test)]
            trace_terminal_preparation("publication_binding", &terminal_invalid());
            return Err(terminal_invalid());
        }
        let selector = read_exact_image::<SELECTOR_BYTES>(&open_fixed_control(
            &paths[4],
            K::File,
            false,
            scratch,
        )?)?;
        let images = [
            read_exact_image::<SLOT_BYTES>(&open_fixed_control(
                &paths[5],
                K::File,
                false,
                scratch,
            )?)?,
            read_exact_image::<SLOT_BYTES>(&open_fixed_control(
                &paths[6],
                K::File,
                false,
                scratch,
            )?)?,
        ];
        let commit = decode_commit(&selector[..COMMIT_BYTES], &scope.nonce).ok();
        let intent = decode_intent(&selector[COMMIT_BYTES..], &scope.nonce).ok();
        let slots = [
            decode_slot(&images[0], &scope.nonce).ok(),
            decode_slot(&images[1], &scope.nonce).ok(),
        ];
        let RecoveryStep::Committed(commit) = recovery_step(commit, intent, slots) else {
            #[cfg(test)]
            trace_terminal_preparation("control_commit", &terminal_invalid());
            return Err(terminal_invalid());
        };
        let image = &images[commit.active];
        let len = number(&image[48..56]) as usize;
        let control =
            WorkspaceControl::decode(&image[56..56 + len]).map_err(|_| terminal_invalid())?;
        if !matches!(
            control.phase,
            WorkspacePhase::Quiescent | WorkspacePhase::Retiring
        ) || control.disposition == WorkspaceDisposition::None
            || control.registered != control.closed
            || control.source_epoch != control.sealed_source
        {
            #[cfg(test)]
            trace_terminal_preparation("terminal_control", &terminal_invalid());
            return Err(terminal_invalid());
        }
        validate_metadata_creators(root, scope.root, &control.metadata_creators)
            .map_err(terminal_io)?;
        if workspace_metadata_seal(root, scope.root).map_err(terminal_io)? != control.metadata_seal
        {
            #[cfg(test)]
            trace_terminal_preparation("metadata_seal", &terminal_invalid());
            return Err(terminal_invalid());
        }
        for (path, stamp) in paths.iter().zip(stamps) {
            if let Some(stamp) = stamp {
                stamp.recheck(&open_fixed_control(path, K::File, false, scratch)?)?;
            }
        }
        Ok(Self {
            root: root.to_owned(),
            parent: parent.to_owned(),
            scope,
            control,
            paths,
            stamps,
            barrier_directory,
            _pin: directory.pin_handle()?,
        })
    }
    fn check(
        &self,
        scratch: &mut super::locks::FixedControlScratch,
        grant: &mut super::maintenance_budget::MutationGrant,
    ) -> Result<(), super::locks::FixedControlError> {
        use super::locks::{open_fixed_control, FixedControlKind as K};
        grant.take_entries(2)?;
        if super::locks::RootedDirectory::open_fixed(&self.root, self.scope.root, false, scratch)?
            .identity()
            != self.scope.root
            || super::locks::RootedDirectory::open_fixed(
                &self.parent,
                self.scope.registry,
                false,
                scratch,
            )?
            .identity()
                != self.scope.registry
        {
            return Err(terminal_invalid());
        }
        if let Some(barrier) = &self.barrier_directory {
            grant.take_entry()?;
            match barrier {
                TerminalBarrierDirectory::Present { path, identity, .. } => {
                    super::locks::RootedDirectory::open_fixed(path, *identity, false, scratch)?;
                }
                TerminalBarrierDirectory::Absent {
                    parent,
                    identity,
                    name,
                    name_len,
                    ..
                } => {
                    let directory = super::locks::RootedDirectory::open_fixed(
                        parent, *identity, false, scratch,
                    )?;
                    grant.take_entry()?;
                    match directory.open_directory_readonly(&name[..usize::from(*name_len)]) {
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                        Err(error) => return Err(error.into()),
                        Ok(_) => return Err(terminal_invalid()),
                    }
                }
            }
        }
        for (path, stamp) in self.paths.iter().zip(self.stamps) {
            grant.take_entry()?;
            match (open_fixed_control(path, K::File, false, scratch), stamp) {
                (Ok(file), Some(stamp)) => stamp.recheck(&file)?,
                (Err(super::locks::FixedControlError::Io(error)), None)
                    if error.kind() == std::io::ErrorKind::NotFound => {}
                (Err(error), _) => return Err(error),
                _ => return Err(terminal_invalid()),
            }
        }
        Ok(())
    }
    fn lock(
        &self,
        index: usize,
        scratch: &mut super::locks::FixedControlScratch,
        grant: &mut super::maintenance_budget::MutationGrant,
    ) -> Result<super::locks::FixedLockedFile, super::locks::FixedControlError> {
        grant.take_entry()?;
        let file = super::locks::open_fixed_control(
            &self.paths[index],
            super::locks::FixedControlKind::File,
            true,
            scratch,
        )?;
        self.stamps[index]
            .ok_or_else(terminal_invalid)?
            .recheck(&file)?;
        super::locks::FixedLockedFile::try_lock(file, super::locks::LockMode::Exclusive)?.ok_or(
            super::locks::FixedControlError::Invalid(super::locks::FixedControlProblem::Busy),
        )
    }
}
/// Prepare only genuine registered, durably terminal roots. A persisted external
/// phase-parent association requires its OWN terminal run proof. External
/// barrier identity is fixed by the real owner closure, never nested Empty.
#[cfg(test)]
#[inline(never)]
pub(crate) fn prepare_terminal_workspace(
    root: &std::path::Path,
    domain: &super::maintenance_ownership::ReferenceDomain,
    memory: &super::maintenance_budget::CleanupMemory,
) -> Result<PreparedTerminalWorkspace, super::locks::FixedControlError> {
    prepare_terminal_workspace_boxed(root, domain, memory)
        .map(super::maintenance_budget::MemoryBox::into_inner)
}
/// Scoped authority exists only while actual gate, owner, writer and selector
/// locks remain held. It cannot be cloned, serialized or moved off the callback.
pub(crate) struct TerminalWorkspaceLease<'a> {
    directory: &'a super::locks::RootedDirectory,
    frame: &'a TerminalScopeFrame,
}
impl TerminalWorkspaceLease<'_> {
    pub(crate) fn directory(&self) -> &super::locks::RootedDirectory {
        self.directory
    }
    // SourceE is the original sealed source, distinct from the current/admission epoch.
    #[allow(clippy::misnamed_getters)]
    pub(crate) fn source_epoch(&self) -> u64 {
        self.frame.control.sealed_source
    }
    pub(crate) fn admission_epoch(&self) -> u64 {
        self.frame.control.admission_epoch
    }
    #[cfg(test)]
    pub(crate) fn root_identity(&self) -> super::locks::FileIdentity {
        self.frame.scope.root
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WorkspaceOriginScope {
    pub(crate) root: super::locks::FileIdentity,
    pub(crate) coordination: super::locks::FileIdentity,
    pub(crate) registration: super::locks::FileIdentity,
    pub(crate) publication_binding: super::locks::FileIdentity,
    pub(crate) incarnation: [u8; 32],
    pub(crate) registry: super::locks::FileIdentity,
}
impl TerminalScopeFrame {
    fn origin_scope(&self) -> WorkspaceOriginScope {
        WorkspaceOriginScope {
            root: self.scope.root,
            coordination: self.scope.owner,
            registration: self.stamps[0].unwrap().identity(),
            publication_binding: self.scope.publication_binding,
            incarnation: self.scope.nonce,
            registry: self.scope.origins,
        }
    }
}
impl PreparedTerminalWorkspace {
    pub(crate) fn root(&self) -> &std::path::Path {
        &self.frame.root
    }
    pub(crate) fn origin_scope(&self) -> WorkspaceOriginScope {
        self.frame.origin_scope()
    }
    // SourceE is the original sealed source, distinct from the current/admission epoch.
    #[allow(clippy::misnamed_getters)]
    pub(crate) fn source_epoch(&self) -> u64 {
        self.frame.control.sealed_source
    }
    pub(crate) fn admission_epoch(&self) -> u64 {
        self.frame.control.admission_epoch
    }
}
impl TerminalWorkspaceLease<'_> {
    pub(crate) fn origin_scope(&self) -> WorkspaceOriginScope {
        self.frame.origin_scope()
    }
}

/// Actual O_EXCL mkdir event. Existing directories have no conversion API.
/// The scope guards remain live until its optional Bound-directory receipt is
/// durable; this event never certifies bytes or loader usability.
pub(crate) struct WorkspaceCreatedDirectory {
    directory: super::locks::RootedDirectory,
    parent: super::locks::RootedDirectory,
    binding: WorkspaceOutputBinding,
    scope: WorkspaceOutputLease,
}
impl WorkspaceCreatedDirectory {
    pub(crate) fn from_lifecycle(
        fresh: &crate::process_lifecycle::FreshLifecycleDirectory,
    ) -> Result<Option<Self>, crate::error::NativeError> {
        let path = fresh.path();
        let Some(scope) = WorkspaceOutputLease::acquire(path)? else {
            return Ok(None);
        };
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            return Ok(None);
        };
        if !name.is_ascii() || name.len() > 255 {
            return Ok(None);
        }
        let parent_path = path.parent().ok_or_else(invalid_control_io)?;
        let parent_id = super::locks::path_identity(parent_path)?;
        let parent = super::locks::RootedDirectory::open(parent_path, parent_id)?;
        let directory = parent.open_directory(name.as_bytes())?;
        if directory.identity() != fresh.directory().identity() {
            return Err(invalid_control_io().into());
        }
        let mut operation = [0; 32];
        if getrandom::fill(&mut operation).is_err()
            || super::locks::set_created_file_nonce(&directory.pin_handle()?, &operation).is_err()
        {
            return Ok(None);
        }
        let mut encoded = [0; 255];
        encoded[..name.len()].copy_from_slice(name.as_bytes());
        let binding = WorkspaceOutputBinding {
            root: scope.binding.scope.root,
            coordination: scope.binding.scope.owner,
            registration: scope.binding.scope_file,
            publication_binding: scope.binding.scope.publication_binding,
            incarnation: scope.binding.scope.nonce,
            registry: scope.binding.scope.origins,
            parent: parent.identity(),
            output: directory.identity(),
            operation,
            name: encoded,
            name_len: name.len() as u8,
        };
        parent.sync_namespace()?;
        Ok(Some(Self {
            directory,
            parent,
            binding,
            scope,
        }))
    }

    pub(crate) fn create_new(
        path: &std::path::Path,
    ) -> Result<Option<Self>, crate::error::NativeError> {
        use std::path::Component;
        let Some(scope) = WorkspaceOutputLease::acquire(path)? else {
            return Ok(None);
        };
        let relative = match path.strip_prefix(&scope.binding.root) {
            Ok(path) => path,
            Err(_) => return Ok(None),
        };
        let mut components = relative.components().peekable();
        let mut parent =
            super::locks::RootedDirectory::open(&scope.binding.root, scope.binding.scope.root)?;
        while let Some(component) = components.next() {
            let Component::Normal(name) = component else {
                return Ok(None);
            };
            let Some(name) = name.to_str() else {
                return Ok(None);
            };
            if !name.is_ascii() || name.len() > 255 {
                return Ok(None);
            }
            if components.peek().is_some() {
                parent = parent.open_directory(name.as_bytes())?;
                continue;
            }
            let directory = parent.create_directory(name.as_bytes())?;
            let mut operation = [0; 32];
            if getrandom::fill(&mut operation).is_err()
                || super::locks::set_created_file_nonce(&directory.pin_handle()?, &operation)
                    .is_err()
            {
                return Ok(None);
            }
            let mut encoded = [0; 255];
            encoded[..name.len()].copy_from_slice(name.as_bytes());
            let binding = WorkspaceOutputBinding {
                root: scope.binding.scope.root,
                coordination: scope.binding.scope.owner,
                registration: scope.binding.scope_file,
                publication_binding: scope.binding.scope.publication_binding,
                incarnation: scope.binding.scope.nonce,
                registry: scope.binding.scope.origins,
                parent: parent.identity(),
                output: directory.identity(),
                operation,
                name: encoded,
                name_len: name.len() as u8,
            };
            parent.sync_namespace()?;
            return Ok(Some(Self {
                directory,
                parent,
                binding,
                scope,
            }));
        }
        Ok(None)
    }
    pub(crate) fn origin_binding(&self) -> WorkspaceOutputBinding {
        self.binding
    }
    pub(crate) fn create_origin(
        &self,
    ) -> Result<WorkspaceOriginFile<'_>, crate::error::NativeError> {
        self.scope.revalidate()?;
        if self.directory.identity() != self.binding.output
            || self
                .parent
                .open_directory_readonly(&self.binding.name[..self.binding.name_len as usize])?
                .identity()
                != self.binding.output
            || super::locks::created_file_nonce(&self.directory.pin_handle()?)?
                != Some(self.binding.operation)
        {
            return Err(invalid_control_io().into());
        }
        create_workspace_origin(&self.scope, self.binding, true)
    }
}

/// Retention-only predicate for old producer destructors. Any partial, malformed
/// or inaccessible workspace marker protects residue; this mints NO ownership.
pub(crate) fn workspace_retention_required(path: &std::path::Path) -> bool {
    for (index, ancestor) in path.ancestors().enumerate() {
        if index == 64 {
            return true;
        }
        for name in [
            ".workspace.binding",
            ".workspace.domain.json",
            ".workspace-writers.lock",
        ] {
            match std::fs::symlink_metadata(ancestor.join(name)) {
                Ok(_) => return true,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return true,
            }
        }
    }
    false
}

#[derive(Clone, Copy)]
pub(crate) struct WorkspaceRemovalScope {
    pub(crate) kind: u8,
    pub(crate) root: super::locks::FileIdentity,
    pub(crate) parent: super::locks::FileIdentity,
    pub(crate) nonce: [u8; 32],
    pub(crate) startup_gate: super::locks::FileIdentity,
    pub(crate) parent_reference: (
        super::locks::FileIdentity,
        super::locks::FileIdentity,
        [u8; 32],
        super::locks::FileIdentity,
    ),
    pub(crate) directories: [Option<(super::locks::FileIdentity, [u8; 32])>; 3],
}
impl PreparedTerminalWorkspace {
    pub(crate) fn removal_scope(&self) -> WorkspaceRemovalScope {
        self.frame.removal_scope()
    }
}
impl TerminalScopeFrame {
    fn removal_scope(&self) -> WorkspaceRemovalScope {
        let d = self.scope.created_directories;
        WorkspaceRemovalScope {
            kind: self.scope.kind,
            root: self.scope.root,
            parent: self.scope.registry,
            nonce: self.scope.nonce,
            startup_gate: self.scope.startup_gate,
            parent_reference: (
                self.scope.parent_root,
                self.scope.parent_coordination,
                self.scope.parent_nonce,
                self.scope.parent_cohort,
            ),
            directories: [
                Some((self.scope.origins, self.scope.origins_nonce)),
                d.map(|x| (x[0].identity, x[0].nonce)),
                d.map(|x| (x[1].identity, x[1].nonce)),
            ],
        }
    }
}
impl TerminalWorkspaceLease<'_> {
    pub(crate) fn removal_scope(&self) -> WorkspaceRemovalScope {
        self.frame.removal_scope()
    }
}

impl PreparedTerminalWorkspace {
    pub(crate) fn scope_digest(&self) -> [u8; 32] {
        Sha256::digest(self.frame.scope.encode()).into()
    }
}

/// Creation-only metadata control event. The exact temp and intended final
/// basename are both bound BEFORE first write. This is not loader completion.
pub(crate) struct WorkspaceCreatedControl {
    fresh: crate::process_lifecycle::FreshLifecycleFile,
    final_name: [u8; 255],
    final_len: u8,
    binding: WorkspaceOutputBinding,
    accepted: Option<u64>,
    hash: Sha256,
    receipt: std::cell::Cell<Option<super::locks::FileIdentity>>,
    scope: WorkspaceOutputLease,
}
/// Fact minted only after the actual private O_EXCL creator's accepted writes
/// and successful atomic publication; no constructor/serde/Clone escape.
pub(crate) struct WorkspaceControlPublication {
    binding: WorkspaceOutputBinding,
    final_name: [u8; 255],
    final_len: u8,
    len: u64,
    digest: [u8; 32],
    receipt: Option<super::locks::FileIdentity>,
}
type WorkspaceCreationParts = (WorkspaceOutputLease, WorkspaceOutputBinding, [u8; 255], u8);

// The fresh creator token stays inline without an extra unaccounted allocation.
#[allow(clippy::large_enum_variant)]
pub(crate) enum WorkspaceControlFile {
    Plain(crate::process_lifecycle::FreshLifecycleFile),
    Tracked(WorkspaceCreatedControl),
}
impl WorkspaceControlFile {
    pub(crate) fn from_created(
        fresh: crate::process_lifecycle::FreshLifecycleFile,
        final_path: &std::path::Path,
    ) -> Self {
        let prepared = (|| -> Result<Option<WorkspaceCreationParts>, crate::error::NativeError> {
            let path = fresh.path();
            if path.parent() != final_path.parent() {
                return Ok(None);
            }
            let Some(scope) = WorkspaceOutputLease::acquire(path)? else {
                return Ok(None);
            };
            let Some(name) = path.file_name().and_then(|x| x.to_str()) else {
                return Ok(None);
            };
            let Some(final_name) = final_path.file_name().and_then(|x| x.to_str()) else {
                return Ok(None);
            };
            if name.is_empty()
                || name.len() > 255
                || !name.is_ascii()
                || final_name.is_empty()
                || final_name.len() > 255
                || !final_name.is_ascii()
            {
                return Ok(None);
            }
            let mut operation = [0; 32];
            if getrandom::fill(&mut operation).is_err()
                || super::locks::set_created_file_nonce(fresh.file(), &operation).is_err()
            {
                return Ok(None);
            }
            let parent =
                super::locks::path_identity(path.parent().ok_or_else(invalid_control_io)?)?;
            let mut original = [0; 255];
            original[..name.len()].copy_from_slice(name.as_bytes());
            let mut intended = [0; 255];
            intended[..final_name.len()].copy_from_slice(final_name.as_bytes());
            let binding = WorkspaceOutputBinding {
                root: scope.binding.scope.root,
                coordination: scope.binding.scope.owner,
                registration: scope.binding.scope_file,
                publication_binding: scope.binding.scope.publication_binding,
                incarnation: scope.binding.scope.nonce,
                registry: scope.binding.scope.origins,
                parent,
                output: super::locks::file_identity(fresh.file())?,
                operation,
                name: original,
                name_len: name.len() as u8,
            };
            Ok(Some((scope, binding, intended, final_name.len() as u8)))
        })();
        match prepared {
            Ok(Some((scope, binding, final_name, final_len))) => {
                Self::Tracked(WorkspaceCreatedControl {
                    fresh,
                    final_name,
                    final_len,
                    binding,
                    accepted: Some(0),
                    hash: Sha256::new(),
                    receipt: std::cell::Cell::new(None),
                    scope,
                })
            }
            _ => Self::Plain(fresh),
        }
    }
    pub(crate) fn tracking(&self) -> Option<&WorkspaceCreatedControl> {
        match self {
            Self::Tracked(x) => Some(x),
            Self::Plain(_) => None,
        }
    }
    pub(crate) fn publish_recorded(
        self,
        path: &std::path::Path,
    ) -> std::io::Result<Option<WorkspaceControlPublication>> {
        self.finish_control(Some(path))
    }
    pub(crate) fn finish_created(self) -> std::io::Result<()> {
        self.finish_created_recorded().map(|_| ())
    }
    pub(crate) fn finish_created_recorded(
        self,
    ) -> std::io::Result<Option<WorkspaceControlPublication>> {
        self.finish_control(None)
    }
    fn finish_control(
        self,
        destination: Option<&std::path::Path>,
    ) -> std::io::Result<Option<WorkspaceControlPublication>> {
        match self {
            Self::Plain(fresh) => {
                fresh.file().sync_all()?;
                let source = fresh.path().to_owned();
                drop(fresh);
                if let Some(path) = destination {
                    std::fs::rename(source, path)?;
                }
                Ok(None)
            }
            Self::Tracked(control) => {
                let source = control.fresh.path();
                let intended = &control.final_name[..control.final_len as usize];
                let target = destination.unwrap_or(source);
                if target.parent() != source.parent()
                    || target.file_name().map(|x| x.as_encoded_bytes()) != Some(intended)
                {
                    return Err(invalid_control_io());
                }
                control
                    .scope
                    .revalidate()
                    .map_err(|_| invalid_control_io())?;
                let parent_path = source.parent().ok_or_else(invalid_control_io)?;
                let parent = super::locks::RootedDirectory::open_readonly_root(
                    parent_path,
                    control.binding.parent,
                )?;
                let source_name = &control.binding.name[..control.binding.name_len as usize];
                if super::locks::file_identity(&parent.open_metadata_file(source_name)?)
                    .map_err(|_| invalid_control_io())?
                    != control.binding.output
                {
                    return Err(invalid_control_io());
                }
                control.fresh.file().sync_all()?;
                let len = control.accepted;
                let valid = len.is_some_and(|len| {
                    control
                        .fresh
                        .file()
                        .metadata()
                        .is_ok_and(|m| m.len() == len)
                }) && super::locks::created_file_nonce(control.fresh.file())?
                    == Some(control.binding.operation);
                let digest: [u8; 32] = control.hash.clone().finalize().into();
                let fact = valid.then(|| WorkspaceControlPublication {
                    binding: control.binding,
                    final_name: control.final_name,
                    final_len: control.final_len,
                    len: len.unwrap(),
                    digest,
                    receipt: control.receipt.get(),
                });
                let WorkspaceCreatedControl { fresh, scope, .. } = control;
                let source = fresh.path().to_owned();
                drop(fresh);
                if let Some(path) = destination {
                    std::fs::rename(source, path)?;
                }
                drop(scope);
                Ok(fact)
            }
        }
    }
}
impl std::io::Write for WorkspaceControlFile {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(fresh) => {
                let mut file = fresh.file();
                std::io::Write::write(&mut file, bytes)
            }
            Self::Tracked(control) => {
                let mut file = control.fresh.file();
                let count = std::io::Write::write(&mut file, bytes)?;
                control.hash.update(&bytes[..count]);
                control.accepted = control
                    .accepted
                    .and_then(|len| len.checked_add(count as u64));
                Ok(count)
            }
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        let mut file = match self {
            Self::Plain(fresh) => fresh.file(),
            Self::Tracked(control) => control.fresh.file(),
        };
        std::io::Write::flush(&mut file)
    }
}
impl WorkspaceCreatedControl {
    pub(crate) fn origin_binding(&self) -> WorkspaceOutputBinding {
        self.binding
    }
    pub(crate) fn intended_name(&self) -> &[u8] {
        &self.final_name[..self.final_len as usize]
    }
    pub(crate) fn create_origin(
        &self,
    ) -> Result<WorkspaceOriginFile<'_>, crate::error::NativeError> {
        if super::locks::file_identity(self.fresh.file())? != self.binding.output
            || super::locks::created_file_nonce(self.fresh.file())? != Some(self.binding.operation)
        {
            return Err(invalid_control_io().into());
        }
        let origin = create_workspace_origin(&self.scope, self.binding, true)?;
        self.receipt.set(Some(origin.identity()));
        Ok(origin)
    }
}

pub(crate) fn workspace_receipt_nonce(
    root: [u8; 32],
    parent: super::locks::FileIdentity,
    output: super::locks::FileIdentity,
    operation: [u8; 32],
) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"CGW-RECEIPT-01");
    hash.update(root);
    for id in [parent, output] {
        let (a, b) = id.fixed_words();
        hash.update(a.to_le_bytes());
        hash.update(b.to_le_bytes());
    }
    hash.update(operation);
    hash.finalize().into()
}
#[derive(Clone, Copy)]
pub(crate) struct WorkspaceMetadataProof {
    pub(crate) identity: super::locks::FileIdentity,
    pub(crate) operation: [u8; 32],
    pub(crate) receipt: Option<super::locks::FileIdentity>,
}
impl PreparedTerminalWorkspace {
    pub(crate) fn metadata_proofs(&self) -> [Option<WorkspaceMetadataProof>; 3] {
        self.frame.control.metadata_creators.map(|c| {
            c.map(|c| WorkspaceMetadataProof {
                identity: c.identity,
                operation: c.operation,
                receipt: c.receipt,
            })
        })
    }
}

/// Private hardlink name is bound to the actual random creation operation.
/// This pin is special FIFO metadata, never a second link to a payload file.
#[cfg(unix)]
pub(crate) fn workspace_fifo_pin_name(binding: &WorkspaceOutputBinding) -> [u8; 69] {
    let mut name = [0; 69];
    name[..5].copy_from_slice(b"fifo-");
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for (i, byte) in binding.operation.iter().enumerate() {
        name[5 + i * 2] = HEX[(byte >> 4) as usize];
        name[6 + i * 2] = HEX[(byte & 15) as usize];
    }
    name
}
/// Actual mkfifo event, retaining producer exclusion through durable origin.
/// No conversion from an existing FIFO, serialized record or raw file exists.
#[cfg(unix)]
pub(crate) struct WorkspaceCreatedFifo {
    created: super::locks::CreatedContainmentFifo,
    pin: Option<super::locks::CreatedFifoPin>,
    parent: super::locks::RootedDirectory,
    binding: WorkspaceOutputBinding,
    scope: WorkspaceOutputLease,
}
#[cfg(unix)]
impl WorkspaceCreatedFifo {
    pub(crate) fn create_new(
        path: &std::path::Path,
    ) -> Result<Option<Self>, crate::error::NativeError> {
        if path.file_name().and_then(|x| x.to_str()) != Some("writers.fifo") {
            return Ok(None);
        }
        let Some(scope) = WorkspaceOutputLease::acquire(path)? else {
            return Ok(None);
        };
        let relative = path
            .parent()
            .ok_or_else(invalid_control_io)?
            .strip_prefix(&scope.binding.root)
            .map_err(|_| invalid_control_io())?;
        let mut parent =
            super::locks::RootedDirectory::open(&scope.binding.root, scope.binding.scope.root)?;
        for part in relative.components() {
            let std::path::Component::Normal(name) = part else {
                return Err(invalid_control_io().into());
            };
            parent = parent.open_directory(name.as_encoded_bytes())?;
        }
        let mut operation = [0; 32];
        getrandom::fill(&mut operation).map_err(|_| invalid_control_io())?;
        let created = parent.create_containment_fifo()?;
        let mut name = [0; 255];
        name[..12].copy_from_slice(b"writers.fifo");
        let binding = WorkspaceOutputBinding {
            root: scope.binding.scope.root,
            coordination: scope.binding.scope.owner,
            registration: scope.binding.scope_file,
            publication_binding: scope.binding.scope.publication_binding,
            incarnation: scope.binding.scope.nonce,
            registry: scope.binding.scope.origins,
            parent: parent.identity(),
            output: super::locks::file_identity(created.file())?,
            operation,
            name,
            name_len: 12,
        };
        // Pin/origin tracking is optional cleanup metadata. A pin failure
        // preserves the real FIFO for the primary build; create_origin below
        // refuses to attest it unless both actual names/links validate.
        let pin = parent
            .pin_created_containment_fifo(
                &created,
                &scope.origins,
                &workspace_fifo_pin_name(&binding),
            )
            .ok();
        Ok(Some(Self {
            created,
            pin,
            parent,
            binding,
            scope,
        }))
    }
    pub(crate) fn file(&self) -> &std::fs::File {
        self.created.file()
    }
    pub(crate) fn origin_binding(&self) -> WorkspaceOutputBinding {
        self.binding
    }
    pub(crate) fn create_origin(
        &self,
    ) -> Result<WorkspaceOriginFile<'_>, crate::error::NativeError> {
        self.scope.revalidate()?;
        let pin = self.pin.as_ref().ok_or_else(invalid_control_io)?;
        if pin.identity()? != self.binding.output {
            return Err(invalid_control_io().into());
        }
        self.parent
            .open_pinned_fifo(b"writers.fifo", self.binding.output, 2)?;
        self.scope.origins.open_pinned_fifo(
            &workspace_fifo_pin_name(&self.binding),
            self.binding.output,
            2,
        )?;
        create_workspace_origin(&self.scope, self.binding, true)
    }
}
