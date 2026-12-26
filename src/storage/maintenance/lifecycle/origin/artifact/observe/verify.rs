use super::super::{
    files::{
        named::{payload_identity, receipt_identity},
        recheck::recheck,
    },
    scope::observe_scope,
    OriginFacts, OriginObservation,
};
use crate::error::NativeError;
use std::fs::File;
use {crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory};

pub(super) fn current(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    receipt: &File,
    before: FixedFileStamp,
    facts: OriginFacts,
    require_named: bool,
) -> Result<OriginObservation, NativeError> {
    recheck(before, receipt)?;
    if receipt_identity(directory)? != facts.receipt
        || (require_named && payload_identity(directory)? != facts.payload)
    {
        return Ok(OriginObservation::Unknown(
            "origin_named_incarnation_changed",
        ));
    }
    if observe_scope(root)? != Some(facts.scope) {
        return Ok(OriginObservation::Unknown("origin_scope_changed"));
    }
    Ok(OriginObservation::Observed(facts))
}
