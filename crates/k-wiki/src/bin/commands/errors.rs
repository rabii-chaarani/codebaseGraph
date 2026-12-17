use super::*;
pub(super) fn transport_error(error: WikiApiError) -> TransportError {
    TransportError {
        code: error.code,
        message: error.message,
        details: error.details,
        retryable: error.retryable,
    }
}

pub(super) fn serialization_error(_error: serde_json::Error) -> TransportError {
    TransportError::new("invalid_request", "response could not be serialized")
}

pub(super) fn unexpected_response() -> TransportError {
    TransportError::new("invalid_request", "wiki returned an unexpected response")
}
