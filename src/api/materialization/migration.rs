//! The existing destination writer encloses the syntax lease, full source
//! observation and final validation. Legacy graph bytes are never repurposed.
use super::{build_request, MaterializeOptions};
use crate::{
    api::{
        context::{RepoPaths, RepositoryIdentity},
        syntax,
    },
    error::NativeError,
    protocol::{
        NativeSyntaxMaterializationRequest as Request,
        NativeSyntaxMaterializationResponse as Response,
    },
    scan::syntax::collect,
    storage::{
        locks::{path_identity, FileIdentity, RootedDirectory, WriterLease},
        syntax::{SyntaxInput, SyntaxRefresh, Writer},
    },
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};
mod authority;
pub(crate) mod destination;
mod selection;

type Result<T> = std::result::Result<T, NativeError>;
fn invalid(reason: impl ToString) -> NativeError {
    NativeError::InvalidInput(reason.to_string())
}

pub(super) fn run(
    options: &MaterializeOptions,
    owner: &RepositoryIdentity,
    request: &Request,
) -> std::result::Result<Response, String> {
    let path = syntax::store(&owner.repo_root).map_err(|e| e.message)?;
    let authority = authority::acquire(owner).map_err(|e| e.to_string())?;
    publish(options, owner, request, path, authority).map_err(|e| e.to_string())
}

fn publish(
    options: &MaterializeOptions,
    owner: &RepositoryIdentity,
    request: &Request,
    path: PathBuf,
    authority: authority::Authority,
) -> Result<Response> {
    if options.native_request.is_some() {
        return Err(invalid(
            "native legacy requests cannot publish syntax generations",
        ));
    }

    let destination = destination::Destination::open(&owner.repo_root, path)?;
    let writer = Writer::acquire(&destination.path)?;
    let inputs = collect(request)?;
    let before = selection::snapshot(&inputs);
    selection::preflight(&destination.path, &inputs)?;
    let diff = selection::changes(&destination.path, &before);
    let outcome = writer.publish_checked(inputs, owner.storage_root.is_none(), || {
        selection::validate(options, &before)?;
        authority.validate(owner)?;
        destination.validate()
    })?;
    Ok(Response {
        diff,
        ..report(outcome, before.len(), authority.has_legacy())
    })
}

fn report(outcome: SyntaxRefresh, count: usize, legacy: bool) -> Response {
    Response {
        active_generation: Some(crate::hash::hex_lower(&outcome.generation)),
        storage_format: "syntax-v6".into(),
        skipped: !outcome.published,
        cleanup_pending: legacy,
        artifacts_rebuilt: outcome.parsed,
        artifacts_reused: count.saturating_sub(outcome.parsed),
        ..Response::default()
    }
}
