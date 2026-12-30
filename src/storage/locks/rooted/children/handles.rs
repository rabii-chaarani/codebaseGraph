#[cfg(unix)]
mod unix;
mod validation;
#[cfg(windows)]
mod windows;

use super::RootedDirectory;
use crate::storage::locks::rooted::name::checked_relative_name;
use std::{fs::File, io};

#[derive(Clone, Copy)]
struct RelativeOpen {
    create: bool,
    directory: bool,
    delete: bool,
    write: bool,
    metadata_only: bool,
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
        self.relative_handle_access(name, create, directory, delete, write, false)
    }

    pub(super) fn relative_handle_access(
        &self,
        name: &[u8],
        create: bool,
        directory: bool,
        delete: bool,
        write: bool,
        metadata_only: bool,
    ) -> io::Result<File> {
        let basename = checked_relative_name(name)?;
        let options = RelativeOpen {
            create,
            directory,
            delete,
            write,
            metadata_only,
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

impl RootedDirectory {
    /// Traverse an indexed UTF-8 path using retained handles. Fixed control
    /// names keep their separate ASCII-only validation.
    pub(crate) fn source_file(&self, path: &str) -> io::Result<File> {
        let mut parent = None;
        let mut parts = path.split('/').peekable();
        while let Some(part) = parts.next() {
            let directory = parts.peek().is_some();
            let anchor = parent.as_ref().unwrap_or(self);
            let file = anchor.source_component(part, directory)?;
            if !directory {
                return Ok(file);
            }
            let id = crate::storage::locks::file_identity(&file).map_err(io::Error::other)?;
            parent = Some(Self::bound(file, id));
        }
        Err(io::ErrorKind::InvalidInput.into())
    }
    fn source_component(&self, name: &str, directory: bool) -> io::Result<File> {
        if matches!(name, "" | "." | "..")
            || name.contains(['\\', '/', ':', '\0'])
            || !fits_source_name(name, cfg!(windows))
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let options = RelativeOpen {
            create: false,
            directory,
            delete: false,
            write: false,
            metadata_only: false,
        };
        #[cfg(unix)]
        let file = {
            let mut native = [0; 256];
            native[..name.len()].copy_from_slice(name.as_bytes());
            unix::open(&self.directory, &native, options)?
        };
        #[cfg(windows)]
        let file = windows::open(&self.directory, name.as_bytes(), options)?;
        #[cfg(not(any(unix, windows)))]
        let file: File = return Err(io::ErrorKind::Unsupported.into());
        validation::validate_kind(&file, directory)?;
        Ok(file)
    }
}

fn fits_source_name(name: &str, windows: bool) -> bool {
    if windows {
        name.encode_utf16().take(256).count() <= 255
    } else {
        name.len() <= 255
    }
}

#[cfg(test)]
#[test]
fn checks_component_size_in_native_units() {
    let name = "界".repeat(100);
    assert!(fits_source_name(&name, true));
    assert!(!fits_source_name(&name, false));
    assert!(!fits_source_name(&"😀".repeat(128), true));
    assert!(fits_source_name(&"x".repeat(255), true));
}
