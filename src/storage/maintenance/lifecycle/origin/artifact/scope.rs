mod binding;
mod cohort;

use super::{
    files::{recheck::recheck, stable::stamp},
    OriginScope,
};
use crate::error::NativeError;
use {
    crate::storage::locks::file_identity, crate::storage::locks::read_coordination_incarnation,
    crate::storage::locks::RootedDirectory,
};

pub(super) fn observe_scope(root: &RootedDirectory) -> Result<Option<OriginScope>, NativeError> {
    let coordination = root.open_readonly_file(b".use.lock")?;
    let coordination_stamp = stamp(&coordination)?;
    let Some(incarnation) = read_coordination_incarnation(&coordination)? else {
        return Ok(None);
    };
    let Some((cohort, cohort_stamp)) =
        cohort::open(root, coordination_stamp.identity(), incarnation)?
    else {
        return Ok(None);
    };
    let Some((binding_file, binding)) =
        binding::open(root, coordination_stamp.identity(), incarnation)?
    else {
        return Ok(None);
    };
    recheck(coordination_stamp, &coordination)?;
    recheck(cohort_stamp, &cohort)?;
    Ok(Some(OriginScope {
        root: root.identity(),
        coordination: coordination_stamp.identity(),
        cohort: cohort_stamp.identity(),
        publication_binding: file_identity(&binding_file)?,
        selector: binding.selector,
        incarnation,
    }))
}
