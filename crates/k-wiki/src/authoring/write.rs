mod atomic;
mod document;
mod errors;
mod io;
mod noop;
mod validation;
pub(crate) use atomic::{content_hash, write_atomically};
pub(super) use document::{parse_document, render_document};
pub trait AuthoringValidator {
    fn validate(&self, request: ValidationTarget<'_>) -> Result<(), AuthoringError>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValidationTargetKind {
    BundleIndex,
    ConceptPage,
}

#[derive(Clone, Copy, Debug)]
pub struct ValidationTarget<'a> {
    pub kind: ValidationTargetKind,
    pub bundle_id: &'a str,
    pub source_path: &'a str,
    pub content: &'a str,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NoopValidator;

#[derive(Clone, Copy, Debug, Default)]
pub struct ConformanceAuthoringValidator;

pub trait RefreshNotifier {
    fn notify(&self, event: &RefreshEvent);
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RefreshOperation {
    BundleCreated,
    PageCreated,
    PagePopulated,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefreshEvent {
    pub operation: RefreshOperation,
    pub bundle_id: String,
    pub source_path: String,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NoopRefreshNotifier;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthoringError {
    code: &'static str,
    message: String,
}

mod targets;
#[cfg(test)]
mod tests;
