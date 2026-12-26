use super::super::{LegacyCacheCertificate, LegacyIssue, LEGACY_CERTIFICATE_BYTES};
use sha2::{Digest, Sha256};

mod decode;
mod encode;
mod facts;

pub(in crate::storage::maintenance::legacy::association) fn chain_certificate(
    chain: &mut [u8; 32],
    certificate: &LegacyCacheCertificate,
) -> Result<(), LegacyIssue> {
    let mut hash = Sha256::new();
    hash.update(b"CGLegacyCertificateChain01");
    hash.update(*chain);
    hash.update(certificate.digest()?);
    *chain = hash.finalize().into();
    Ok(())
}

impl LegacyCacheCertificate {
    pub(crate) fn digest(&self) -> Result<[u8; 32], LegacyIssue> {
        let mut bytes = [0; LEGACY_CERTIFICATE_BYTES];
        self.encode(&mut bytes);
        Ok(Sha256::digest(bytes).into())
    }
}
