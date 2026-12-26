use super::FixedControlError;

impl std::fmt::Display for FixedControlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => std::fmt::Display::fmt(error, f),
            Self::Invalid(problem) => write!(f, "invalid cleanup control: {problem:?}"),
            Self::Resource(limit) => write!(f, "cleanup resource limit: {limit:?}"),
            Self::Grant(limit) => write!(f, "cleanup mutation allowance: {limit:?}"),
        }
    }
}
impl std::error::Error for FixedControlError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}
