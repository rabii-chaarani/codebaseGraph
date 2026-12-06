mod bounded;
mod positioned;

use std::fs::File;

pub(in crate::storage::maintenance::collection::references::parser) struct Source<'a> {
    pub(in crate::storage::maintenance::collection::references::parser) file: &'a File,
    pub(in crate::storage::maintenance::collection::references::parser) len: u64,
}
pub(in crate::storage::maintenance::collection::references::parser) use self::bounded::Input;
