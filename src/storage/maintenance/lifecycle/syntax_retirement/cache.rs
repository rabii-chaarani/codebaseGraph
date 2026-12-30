//! Only after durable pair retirement, while all original guards are held.
//! An interrupted attempt leaves the remaining cache to normal maintenance.
use super::*;
use crate::storage::maintenance::{
    legacy::association::LegacyCacheCertificate,
    lifecycle::retirement::{observe_direct, DirectDisposition},
};
const LEAF: &[u8] = b"partition.json";

impl DirectRetirement<'_> {
    pub(super) fn retire_partitions(
        &self,
        proof: &association::Verified,
        writer: &mut Disposal<'_>,
        mutation: &ReferenceMutation<'_>,
    ) -> Result<()> {
        #[cfg(test)]
        if let Some(path) = super::REPLACE_AFTER_PAIR.take() {
            std::fs::write(path, b"changed after retirement")?;
        }
        let root = RootedDirectory::open(
            self.domain.artifact_root(),
            proof.association.artifact_root_identity(),
        )?;
        for entry in proof.certificates() {
            let cert = entry?;
            let key = crate::hash::hex_lower(&cert.key());
            let dir = partition(&root, key.as_bytes())?;
            verify_payload(&dir, &cert)?;
            writer.verify()?;
            self.check_retired(mutation)?;
            let current = partition(&root, key.as_bytes())?;
            if current.identity() != dir.identity()
                || stamp(&current.open_readonly_file(LEAF)?)? != cert.stamp()
            {
                return Err(invalid("Direct cache binding changed"));
            }
            current.unlink_file(LEAF, cert.stamp().identity())?;
            current.sync_namespace()?;
        }
        Ok(())
    }

    fn check_retired(&self, mutation: &ReferenceMutation<'_>) -> Result<()> {
        self.check_guards(mutation)?;
        if present(self.layout.db_path())?
            || present(self.layout.manifest_path())?
            || present(&self.layout.journal_path())?
            || observe_direct(self.layout)? != DirectDisposition::Retired
        {
            return Err(invalid("Direct retirement no longer current"));
        }
        Ok(())
    }
}

fn partition(root: &RootedDirectory, key: &[u8]) -> Result<RootedDirectory> {
    Ok(root
        .open_directory_readonly(&key[..2])?
        .open_directory(key)?)
}

fn verify_payload(dir: &RootedDirectory, cert: &LegacyCacheCertificate) -> Result<()> {
    let file = dir.open_readonly_file(LEAF)?;
    if stamp(&file)? != cert.stamp()
        || crate::hash::digest_file(file, &|| false)?
            != crate::hash::hex_lower(&cert.payload_digest())
    {
        return Err(invalid("Direct cache certificate changed"));
    }
    Ok(())
}
