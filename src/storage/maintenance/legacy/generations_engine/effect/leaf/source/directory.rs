use super::super::cache;
use super::{FixedControlError, LeafAction, LegacyEnrollmentAuthority};
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::legacy::generations_engine::{key_name, CACHE};

pub(super) struct Directories<'a> {
    pub(super) key: [u8; 64],
    pub(super) cache: Option<(RootedDirectory, RootedDirectory)>,
    pub(super) cache_leaf: bool,
    member: &'a RootedDirectory,
}

pub(super) fn capture<'a>(
    authority: &'a LegacyEnrollmentAuthority<'_>,
    action: &LeafAction,
) -> Result<Directories<'a>, FixedControlError> {
    let key = key_name(action.control.key);
    let cache_leaf = action.control.index == CACHE;
    let cache = if cache_leaf {
        cache::open_cache_under_guard(
            authority.artifact_directory(),
            &key,
            action.control.parent,
            action.control.directory,
        )?
    } else {
        None
    };
    Ok(Directories {
        key,
        cache,
        cache_leaf,
        member: authority.member_directory(),
    })
}

impl Directories<'_> {
    pub(super) fn parent(&self) -> &RootedDirectory {
        self.cache
            .as_ref()
            .map(|(_, directory)| directory)
            .unwrap_or(self.member)
    }
}
