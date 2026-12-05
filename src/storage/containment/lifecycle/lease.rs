use fs2::FileExt;
use std::{
    fs::{File, OpenOptions},
    path::Path,
};

pub(super) enum LeaseProbe {
    Held(File),
    Missing,
    Unavailable,
}

pub(super) fn try_existing_lease(path: &Path) -> LeaseProbe {
    let lease = match OpenOptions::new()
        .read(true)
        .write(true)
        .open(path.join("lease"))
    {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return LeaseProbe::Missing,
        Err(_) => return LeaseProbe::Unavailable,
    };
    if lease.try_lock_exclusive().is_err() {
        return LeaseProbe::Unavailable;
    }
    LeaseProbe::Held(lease)
}
