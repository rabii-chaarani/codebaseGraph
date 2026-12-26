//! OKF knowledge wiki.
//!
//! The crate keeps OKF source semantics separate from the source graph and
//! exposes one normalized projection to every transport.

mod domain;
pub use domain::*;

pub mod adapters;
pub mod api;
pub mod authoring;
pub mod graph_context;
pub mod projection;
pub mod refresh;
pub mod render;
pub mod service;
mod source_document;

pub const WIKI_SCHEMA_VERSION: u32 = 1;
#[cfg(test)]
mod tests;
