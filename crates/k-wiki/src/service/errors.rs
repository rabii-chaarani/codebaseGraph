use super::*;
pub(super) fn memory_error(code: &'static str, message: String) -> WikiApiError {
    WikiApiError::new(code, message)
}

pub(super) fn authoring_error(error: AuthoringError) -> WikiApiError {
    WikiApiError::new(error.code(), safe_authoring_message(error.message()))
}

pub(super) fn safe_authoring_message(message: &str) -> String {
    if Path::new(message).is_absolute()
        || message.contains("`/")
        || message.contains(" /")
        || message.contains(":\\")
    {
        "authoring operation failed".to_string()
    } else {
        message.to_string()
    }
}
