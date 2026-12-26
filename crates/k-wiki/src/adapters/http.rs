#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpServeOptions {
    pub host: String,
    pub port: u16,
}

mod errors;
mod files;
mod handlers;
mod headers;
mod mime;
mod options;
mod paths;
mod redaction;
mod routes;
pub use binding::is_local_host;
pub use errors::{safe_error_response, status_for_error_code};
pub use headers::{apply_security_headers, security_headers};
mod binding;
pub use routes::{preview_router, router};
#[cfg(test)]
mod tests;
