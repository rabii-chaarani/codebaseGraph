mod frames;
mod verify;

use super::{
    files::named::open_stamped_receipt, history::ReceiptBinding, scope::observe_scope, OriginFacts,
    OriginObservation, FRAME, MAX_BYTES,
};
use crate::error::NativeError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use std::fs::{File, Metadata};
use {crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory};

/// Noncreating observation. Complete facts require stable byte integrity.
/// The caller separately proves references and authority.
#[cfg(test)]
pub(crate) fn observe_artifact_origin(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    payload: &File,
    key: [u8; 32],
    memory: &CleanupMemory,
) -> Result<OriginObservation, NativeError> {
    observe_artifact_origin_checked(
        root,
        directory,
        payload,
        key,
        memory,
        ArtifactAddress::Named,
        &|| false,
    )
}

pub(crate) enum ArtifactAddress {
    Named,
    /// The caller has proved the private address and incarnation from the durable journal.
    Detached,
}

pub(crate) fn observe_artifact_origin_checked(
    root: &RootedDirectory,
    directory: &RootedDirectory,
    payload: &File,
    key: [u8; 32],
    memory: &CleanupMemory,
    address: ArtifactAddress,
    cancel: &dyn Fn() -> bool,
) -> Result<OriginObservation, NativeError> {
    let _floor = memory
        .reserve(observation_floor())
        .map_err(|_| NativeError::InvalidInput("artifact_origin_memory_limit".into()))?;
    let Ok(Some(scope)) = observe_scope(root) else {
        return Ok(OriginObservation::Unknown("root_origin_scope_unverified"));
    };
    let Some((file, before)) = open_stamped_receipt(directory)? else {
        return Ok(OriginObservation::Missing);
    };
    let binding = ReceiptBinding::new(scope, key, directory.identity(), before.identity());
    let observation = frames::read(&file, before, &binding, payload, cancel)?;
    let OriginObservation::Observed(facts) = observation else {
        return Ok(observation);
    };
    let named = matches!(address, ArtifactAddress::Named);
    verify::current(root, directory, &file, before, facts, named)
}

fn observation_floor() -> usize {
    std::mem::size_of::<OriginFacts>() * 5
        + MAX_BYTES
        + FRAME
        + 1024
        + 8192
        + std::mem::size_of::<FixedFileStamp>() * 8
        + std::mem::size_of::<Metadata>() * 8
        + std::mem::size_of::<RootedDirectory>() * 4
        + 2048
}
