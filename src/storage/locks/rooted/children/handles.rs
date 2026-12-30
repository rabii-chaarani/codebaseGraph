#[cfg(unix)]
mod unix;
mod validation;
#[cfg(windows)]
mod windows;

use super::RootedDirectory;
use crate::storage::locks::rooted::name::checked_relative_name;
use std::{fs::File, io};

#[derive(Clone, Copy)]
pub(super) enum Access {
    Ordinary,
    Metadata,
    Database,
}

#[derive(Clone, Copy)]
struct RelativeOpen {
    create: bool,
    directory: bool,
    delete: bool,
    write: bool,
    access: Access,
}

impl RootedDirectory {
    pub(in crate::storage::locks::rooted) fn relative_handle(
        &self,
        name: &[u8],
        create: bool,
        directory: bool,
        delete: bool,
        write: bool,
    ) -> io::Result<File> {
        self.relative_handle_access(name, create, directory, delete, write, Access::Ordinary)
    }

    pub(super) fn relative_handle_access(
        &self,
        name: &[u8],
        create: bool,
        directory: bool,
        delete: bool,
        write: bool,
        access: Access,
    ) -> io::Result<File> {
        let basename = checked_relative_name(name)?;
        let options = RelativeOpen {
            create,
            directory,
            delete,
            write,
            access,
        };
        #[cfg(unix)]
        let file = unix::open(&self.directory, &basename, options)?;
        #[cfg(windows)]
        let file = windows::open(&self.directory, &basename[..name.len()], options)?;
        #[cfg(not(any(unix, windows)))]
        return Err(io::ErrorKind::Unsupported.into());
        validation::validate_kind(&file, directory)?;
        Ok(file)
    }
}
