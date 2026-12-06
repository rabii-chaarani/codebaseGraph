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
pub(crate) use workspace::output::scope::WorkspaceOriginScope;
pub(crate) use workspace::registration::WorkspaceRegistration;
pub(crate) use workspace::startup::WorkspaceStartupBinding;
#[cfg(test)]
pub(crate) use workspace::terminal::prepare_terminal_workspace;
pub(crate) use workspace::terminal::{
    prepare_terminal_workspace_boxed, with_terminal_workspace, PreparedTerminalWorkspace,
    TerminalWorkspaceLease, WorkspaceRemovalScope,
};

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
fn terminal_invalid() -> super::locks::FixedControlError {
    super::locks::FixedControlError::Invalid(super::locks::FixedControlProblem::InvalidRecord)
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
