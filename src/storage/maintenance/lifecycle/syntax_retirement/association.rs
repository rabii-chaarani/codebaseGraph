use super::*;
use crate::storage::maintenance::{
    collection::budget::ReservedBytes,
    legacy::association::{
        LegacyAssociation, LegacyAssociationPreparation, LegacyCacheCertificate, LegacyIssue,
        LegacyProgress, ReplayLegacyCertificates, LEGACY_CERTIFICATE_BYTES,
    },
};
use std::fs::File;

// Each cache is verified exactly once by the historical format validator.
// No proof survives this attempt. On restart, validate everything again.
pub(super) struct Verified {
    pub(super) association: LegacyAssociation,
    proofs: Certificates,
}

impl Verified {
    pub(super) fn certificates(&self) -> impl Iterator<Item = Result<LegacyCacheCertificate>> + '_ {
        self.proofs.bytes.as_slice()[..self.proofs.len]
            .as_chunks::<LEGACY_CERTIFICATE_BYTES>()
            .0
            .iter()
            .map(|frame| {
                LegacyCacheCertificate::decode(frame).map_err(|_| invalid("invalid cache proof"))
            })
    }
}

struct Certificates {
    bytes: ReservedBytes,
    len: usize,
}

impl Certificates {
    fn push(&mut self, value: LegacyCacheCertificate) -> std::result::Result<(), LegacyIssue> {
        let slot = self
            .bytes
            .as_mut_slice()
            .get_mut(self.len..self.len + LEGACY_CERTIFICATE_BYTES)
            .ok_or(LegacyIssue::Unknown)?;
        value.encode(slot.try_into().map_err(|_| LegacyIssue::Unknown)?);
        self.len += LEGACY_CERTIFICATE_BYTES;
        Ok(())
    }
}

impl ReplayLegacyCertificates for Certificates {
    fn replay(
        &self,
        _: &CleanupMemory,
        emit: &mut dyn FnMut(LegacyCacheCertificate) -> std::result::Result<(), LegacyIssue>,
    ) -> std::result::Result<(), LegacyIssue> {
        let (frames, rest) =
            self.bytes.as_slice()[..self.len].as_chunks::<LEGACY_CERTIFICATE_BYTES>();
        if !rest.is_empty() {
            return Err(LegacyIssue::Unknown);
        }
        for frame in frames {
            emit(LegacyCacheCertificate::decode(frame)?)?;
        }
        Ok(())
    }
}

pub(super) fn verify(
    repo: &Path,
    domain: &ReferenceDomain,
    epoch: ReferenceEpoch,
    db: File,
    manifest: File,
    memory: &CleanupMemory,
) -> Result<Verified> {
    let root = RootedDirectory::open_readonly_root(
        domain.artifact_root(),
        path_identity(domain.artifact_root())?,
    )?;
    let mut job = LegacyAssociationPreparation::new(
        db,
        manifest,
        root,
        domain.artifact_root(),
        repo,
        epoch,
        memory,
    )
    .map_err(|_| invalid("legacy Direct association unavailable"))?;
    collect(&mut job, domain, memory).map_err(|_| invalid("legacy Direct association unverified"))
}

fn collect(
    job: &mut LegacyAssociationPreparation,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> std::result::Result<Verified, LegacyIssue> {
    let limit = MAINTENANCE_MEMORY_BYTES / 2;
    let mut proofs = Certificates {
        bytes: memory.reserve(limit)?.bytes(limit)?,
        len: 0,
    };
    loop {
        match job.advance_with_certificates(domain, memory, &|| false, &proofs)? {
            LegacyProgress::Pending => (),
            LegacyProgress::CacheValidated(cert) => {
                proofs.push(cert)?;
                job.acknowledge_cache(cert.digest()?)?;
            }
            LegacyProgress::Complete(association) => {
                return Ok(Verified {
                    association,
                    proofs,
                })
            }
        }
    }
}
