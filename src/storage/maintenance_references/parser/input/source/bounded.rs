mod read;

use super::Source;

pub(in crate::storage::maintenance_references::parser) struct Input<'a> {
    pub(in crate::storage::maintenance_references::parser) source: &'a Source<'a>,
    pub(in crate::storage::maintenance_references::parser) offset: u64,
    pub(in crate::storage::maintenance_references::parser) end: u64,
}
