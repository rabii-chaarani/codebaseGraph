pub mod cli;
pub mod http;
pub mod install;
pub mod mcp;

use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct TransportPayload {
    pub text: String,
    pub structured: Value,
    /// Process status for a completed command whose output remains valid.
    pub exit_code: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TransportError {
    pub code: String,
    pub message: String,
    pub details: Option<Value>,
    pub retryable: bool,
}

#[cfg(test)]
mod tests;
mod transport;
