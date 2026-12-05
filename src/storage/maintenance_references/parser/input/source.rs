mod bounded;
mod positioned;

use std::fs::File;

pub(in crate::storage::maintenance_references::parser) struct Source<'a> {
    pub(in crate::storage::maintenance_references::parser) file: &'a File,
    pub(in crate::storage::maintenance_references::parser) len: u64,
}
pub(in crate::storage::maintenance_references::parser) use self::bounded::Input;
