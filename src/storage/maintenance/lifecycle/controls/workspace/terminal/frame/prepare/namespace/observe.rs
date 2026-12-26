use super::super::{Entry, FixedControlError, FixedControlScratch, FrameFiles};
use super::{scope, validate, ObservedNamespace, Path, TerminalBarrierDirectory};

pub(in super::super) fn observe<'a>(
    root: &'a Path,
    files: &FrameFiles,
    scratch: &mut FixedControlScratch,
) -> Result<ObservedNamespace<'a>, FixedControlError> {
    let scope_file = files.open(Entry::Scope, scratch)?;
    let (scope, directory) = scope::open(root, &scope_file, files.identity(Entry::Parent))?;
    let barrier_directory = files
        .stamp(Entry::Barrier)
        .map(|_| TerminalBarrierDirectory::observe(root, files.path(Entry::Barrier), scratch))
        .transpose()?;
    let parent = validate::parent(root, &scope, files, scratch)?;
    Ok(ObservedNamespace {
        scope,
        directory,
        barrier_directory,
        parent,
        _scope_file: scope_file,
    })
}
