mod invoke;

use super::super::PreparedPrivateMetadata;
use super::{locks, request::Request, verify, AdmissionError, Apply, MutationGrant};

pub(super) fn with_metadata(
    prepared: &mut PreparedPrivateMetadata,
    request: Request<'_>,
    grant: &mut MutationGrant,
    apply: &mut Apply<'_>,
) -> Result<(), AdmissionError> {
    grant.check()?;
    let Request { supplied, effects } = request;
    let root = locks::acquire_root(prepared, supplied.root, grant)?;
    let selector = locks::acquire_selector(prepared, supplied.selector, grant)?;
    verify::recheck(prepared, selector.file(), grant)?;
    if !effects.reserved {
        grant.take_entries(effects.entries)?;
    }
    invoke::apply(prepared, selector.guard(), grant, effects.entries, apply)?;
    drop(selector);
    drop(root);
    Ok(())
}
