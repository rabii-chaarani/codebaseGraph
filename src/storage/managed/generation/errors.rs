use std::path::PathBuf;

#[derive(Debug)]
pub(in crate::storage::managed) enum ManagedValidationError {
    MissingReady(PathBuf),
    StaleBaseGeneration {
        expected: Option<String>,
        found: Option<String>,
    },
}

impl std::fmt::Display for ManagedValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Report the original persisted ID when a stale run loses publication.
        match self {
            Self::MissingReady(path) => {
                write!(
                    formatter,
                    "candidate generation is not ready: {}",
                    path.display()
                )
            }
            Self::StaleBaseGeneration { expected, found } => write!(
                formatter,
                "stale generation base; expected active {:?}, found {:?}",
                expected, found
            ),
        }
    }
}
