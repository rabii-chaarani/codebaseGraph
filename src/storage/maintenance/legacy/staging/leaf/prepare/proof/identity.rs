use super::SourceProof;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

impl SourceProof {
    pub(super) fn matches_job(&self, root: &RootedDirectory) -> bool {
        self.original.phase() == LegacyPhase::Preparing
            && self.current.phase() == LegacyPhase::Retiring
            && self.current.same_job_source(&self.original)
            && self.original.context_digest() == self.association.source_context
            && self.certificate.source_context == self.association.source_context
            && self.certificate.row.parent == self.association.root
            && root.identity() == self.association.root
    }
}
