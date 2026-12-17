use super::*;
impl fmt::Display for ProjectionStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "projection store I/O failed: {error}"),
            Self::Serde(error) => write!(f, "projection store serialization failed: {error}"),
            Self::StaleGeneration { attempted, latest } => write!(
                f,
                "stale generation token {attempted} cannot publish after {latest}"
            ),
            Self::Validation(message) => write!(f, "projection validation failed: {message}"),
            Self::FailureInjected(point) => write!(f, "failure injected at {point:?}"),
        }
    }
}

impl std::error::Error for ProjectionStoreError {}

impl From<io::Error> for ProjectionStoreError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for ProjectionStoreError {
    fn from(value: serde_json::Error) -> Self {
        Self::Serde(value)
    }
}
