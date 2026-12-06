use super::{io, FileIdentity, LegacyClosedVersion, RootedDirectory};

pub(super) fn eligible(
    generations: &RootedDirectory,
    root: FileIdentity,
    active_source: Option<LegacyClosedVersion>,
    entry: &[u8],
) -> io::Result<bool> {
    let Ok(directory) = generations.open_directory_readonly(entry) else {
        return Ok(false);
    };
    if active_source.is_some_and(|source| {
        source.root_identity() != root || source.member_identity() != directory.identity()
    }) {
        return Ok(false);
    }
    match directory.open_readonly_file(b".generation-origin") {
        Ok(_) => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error),
    }
}
