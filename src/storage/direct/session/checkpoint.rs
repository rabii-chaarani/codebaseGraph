use super::{DirectWriteSession, NativeError};

use std::fs::File;

mod binding;

type Validator = fn(&mut File, &mut File) -> std::io::Result<bool>;

mod admission;
mod reservation;
pub(super) use admission::admit;
pub(crate) use reservation::CandidateReservation;
mod recheck;
mod remove;
impl DirectWriteSession {
    pub(crate) fn clear_interrupted_checkpoint(
        &self,
        validate: Validator,
    ) -> Result<(), NativeError> {
        self.writer_lease()?;
        self.store.require_unjournaled()?;
        self.store.ensure_publication_registry_empty()?;
        if self.store.require_clear_checkpoint().is_ok() {
            return Ok(());
        }
        let pin = self.reservation.as_ref().ok_or_else(unbound)?;
        let _mutation = self.store.candidate_mutation()?;
        binding::open(&self.store, pin, validate)
            .and_then(|bound| remove::discard(&self.store, bound))
    }
}

fn unbound() -> NativeError {
    NativeError::InvalidInput("preserving unbound Direct candidate checkpoint".into())
}
