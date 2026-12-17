//! Transport-neutral Knowledge Wiki operations.

mod contracts;
mod facade;
mod registry;

pub use contracts::*;
pub use facade::{OkfWikiApi, WikiOperationExecutor};
pub use registry::*;
