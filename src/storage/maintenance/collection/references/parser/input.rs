mod reader;
pub(super) mod source;

pub(crate) use self::reader::manifest_reference_context;

use self::source::Source;
use super::{state::Parser, ReferenceIssue};
use crate::storage::maintenance::collection::budget::CleanupMemory;
