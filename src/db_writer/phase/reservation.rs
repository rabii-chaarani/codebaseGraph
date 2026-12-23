use super::*;
use crate::storage::direct::CandidateReservation;
use std::sync::Arc;

type Reservation = Arc<CandidateReservation>;
thread_local! {
    static CANDIDATE:RefCell<Option<Reservation>>=const {RefCell::new(None)};
}

struct Scope(Option<Reservation>);
impl Drop for Scope {
    fn drop(&mut self) {
        CANDIDATE.with(|slot| slot.replace(self.0.take()));
    }
}

pub(super) fn scoped<T>(candidate: Option<Reservation>, execute: impl FnOnce() -> T) -> T {
    let _scope = Scope(CANDIDATE.with(|slot| slot.replace(candidate)));
    execute()
}

pub(in crate::db_writer) fn schema<T>(
    path: &Path,
    execute: impl FnOnce() -> Result<T, NativeError>,
) -> Result<T, NativeError> {
    let Some(candidate) = CANDIDATE.with(|slot| slot.take()) else {
        return execute();
    };
    let pin = candidate.reserve(path)?;
    let outcome = execute()?;
    candidate.schema_complete(pin)?;
    Ok(outcome)
}
