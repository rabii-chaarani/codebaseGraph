use super::super::CommitFact;
use super::RootPublicationLease;
use crate::error::NativeError;

mod images;
mod preflight;
mod scratch;
mod target;
mod write;

pub(crate) use scratch::PrimaryPublicationScratch;

impl RootPublicationLease<'_, '_> {
    /// Make the next primary control durable before its namespace effect.
    pub(crate) fn publish_primary_control(
        &mut self,
        payload: &[u8],
        scratch: &mut PrimaryPublicationScratch,
    ) -> Result<CommitFact, NativeError> {
        preflight::verify(self)?;
        let next = images::prepare(self.commit, &self.binding.incarnation, payload, scratch)?;
        let data = target::open(self, next.active)?;
        // Partial writes require exact recovery under a fresh lease.
        self.usable = false;
        write::publish(self.selector.file(), &data, scratch)?;
        self.commit = next;
        self.usable = true;
        Ok(next)
    }
}
