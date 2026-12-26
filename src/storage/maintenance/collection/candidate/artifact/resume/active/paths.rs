mod open;

use super::super::super::super::RootedDirectory;
use std::{fs::File, io};

pub(super) struct Handles {
    pub(super) directory: RootedDirectory,
    pub(super) public: io::Result<File>,
    pub(super) private: io::Result<File>,
}
