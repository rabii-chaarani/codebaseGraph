use std::thread::Result as UnwindResult;

use super::super::super::{AttemptOutcome, DriverError};

use super::Completion;

impl Completion {
    pub(super) fn new(outcome: AttemptOutcome) -> Self {
        Self {
            outcome,
            panicked: false,
        }
    }

    pub(super) fn from_callback(result: UnwindResult<Result<AttemptOutcome, DriverError>>) -> Self {
        match result {
            Ok(Ok(outcome)) => Self::new(outcome),
            Ok(Err(error)) => Self::new(AttemptOutcome::Failed(error)),
            Err(_) => Self {
                outcome: AttemptOutcome::Failed(DriverError::Panicked),
                panicked: true,
            },
        }
    }
}
