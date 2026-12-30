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
mod retirement;
mod selection;
pub(crate) use retirement::{complete_supervised, observe_before_dispatch};

type Result<T> = std::result::Result<T, NativeError>;
fn invalid(reason: impl ToString) -> NativeError {
    NativeError::InvalidInput(reason.to_string())
}

pub(super) fn run(
    options: &MaterializeOptions,
    owner: &RepositoryIdentity,
    request: &Request,
) -> std::result::Result<Response, String> {
    if options.native_request.is_some() {
        return Err("native legacy requests cannot publish syntax generations".into());
    }
    writable(options, owner)?;
    let path = syntax::store(&owner.repo_root).map_err(|e| e.message)?;
    let authority = authority::acquire(owner).map_err(|e| e.to_string())?;
    let mut response =
        publish(options, owner, request, path, &authority).map_err(|e| e.to_string())?;
    response.cleanup_pending = false;
    if !options.supervised {
        retirement::finish(owner, authority, &mut response);
        retirement::complete_maintenance(owner, &mut response);
    }
    Ok(response)
}

fn publish(
    options: &MaterializeOptions,
    owner: &RepositoryIdentity,
    request: &Request,
    path: PathBuf,
    authority: &authority::Authority,
) -> Result<Response> {
    let destination = destination::Destination::open(&owner.repo_root, path)?;
    let writer = authority.writer(&destination.path, owner.storage_root.is_some())?;
    let mut diagnostics = Vec::new();
    let inputs = crate::scan::syntax::collect_report(request, &mut diagnostics)?;
    let before = selection::snapshot(&inputs);
    selection::preflight(&destination.path, &inputs)?;
    let existing = crate::api::SyntaxSnapshot::open(&destination.path).ok();
    let diff = selection::changes(existing.as_ref(), &before);
    drop(existing);
    let outcome = writer.publish_checked(inputs, owner.storage_root.is_none(), || {
        revalidate(options, owner, authority, &destination, &before)
    })?;
    let legacy = authority.has_legacy();
    let report = report(outcome, before.len(), legacy, options.progress);
    Ok(Response {
        diff,
        diagnostics,
        ..report
    })
}

fn revalidate(
    options: &MaterializeOptions,
    owner: &RepositoryIdentity,
    authority: &authority::Authority,
    destination: &destination::Destination,
    before: &[selection::Stamp],
) -> Result<()> {
    selection::validate(options, before)?;
    writable(options, owner).map_err(invalid)?;
    authority.validate(owner)?;
    destination.validate()
}
fn writable(
    options: &MaterializeOptions,
    owner: &RepositoryIdentity,
) -> std::result::Result<(), String> {
    let runtime = crate::api::context::resolve_runtime(&crate::api::RepoSelector {
        repo_root: Some(owner.repo_root.clone()),
        config_path: owner.config_path.clone(),
        ..Default::default()
    })?;
    runtime.require_graph_write()?;
    check_mode(options, owner, runtime)
}
fn check_mode(
    options: &MaterializeOptions,
    owner: &RepositoryIdentity,
    runtime: crate::api::context::RepoRuntime,
) -> std::result::Result<(), String> {
    let managed = runtime.storage_root.is_some();
    let dispatched = options.storage_root.is_some() || options.db.is_some();
    if managed != owner.storage_root.is_some()
        || (dispatched && managed != options.storage_root.is_some())
    {
        return Err("storage mode changed before migration".into());
    }
    if !managed && owner.direct_pair() != (runtime.db_path, runtime.manifest_path) {
        return Err("Direct destination changed before migration".into());
    }
    Ok(())
}
fn report(outcome: SyntaxRefresh, count: usize, legacy: bool, progress: bool) -> Response {
    Response {
        active_generation: Some(crate::hash::hex_lower(&outcome.generation)),
        storage_format: "syntax-v6".into(),
        skipped: !outcome.published,
        cleanup_pending: legacy,
        progress_events: if progress {
            vec![crate::protocol::ProgressEvent {
                phase: "parsed".into(),
                current: outcome.parsed,
                total: outcome.parsed,
                path: None,
            }]
        } else {
            vec![]
        },
        artifacts_rebuilt: outcome.parsed,
        artifacts_reused: count.saturating_sub(outcome.parsed),
        ..Response::default()
    }
}

#[cfg(test)]
mod tests;
pub(crate) fn syntax_plan(request: &Request) -> Result<Response> {
    let dir =
        syntax::checked_store(Path::new(&request.source_root)).map_err(|e| invalid(e.message))?;
    let mut diagnostics = Vec::new();
    let inputs = crate::scan::syntax::collect_report(request, &mut diagnostics)?;
    let active = dir
        .join("active")
        .try_exists()?
        .then(|| crate::api::SyntaxSnapshot::open(&dir))
        .transpose()?;
    let diff = selection::changes(active.as_ref(), &selection::snapshot(&inputs));
    let active_generation = active.map(|snapshot| crate::hash::hex_lower(&snapshot.generation()));
    Ok(Response {
        diagnostics,
        artifacts_rebuilt: diff.rebuild_paths().len(),
        artifacts_reused: diff.unchanged.len(),
        diff,
        active_generation,
        storage_format: "syntax-v6".into(),
        ..Default::default()
    })
}
