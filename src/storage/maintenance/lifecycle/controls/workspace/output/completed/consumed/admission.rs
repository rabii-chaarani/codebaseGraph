use super::super::super::super::registration::create::parent;
use super::*;

impl StagingParent {
    pub(crate) fn pin(run: ParentRunScope) -> Result<Self, NativeError> {
        let startup = run.registration().startup_binding();
        let root = RootedDirectory::open(&startup.root, startup.scope.root)?;
        let staging = root.open_directory(b"staging")?;
        Ok(Self { run, staging })
    }

    pub(super) fn current(&self) -> Result<bool, NativeError> {
        parent::admitted(3, Some(&self.run), self.run.domain())
    }
}

impl JsonInput {
    pub(super) fn destination<'a>(
        &self,
        owner: &StagingParent,
        path: &'a std::path::Path,
    ) -> Result<Option<creation::Destination<'a>>, NativeError> {
        let Some(dest) = creation::acquire(path)? else {
            return Ok(None);
        };
        if !self.matches(&dest) || !owner.current()? {
            return Ok(None);
        }
        Ok(Some(dest))
    }
    fn matches(&self, dest: &creation::Destination<'_>) -> bool {
        let binding = self.binding;
        creation::binding::created(
            &dest.scope.binding,
            dest.parent.identity(),
            binding.output,
            binding.operation,
            dest.name,
        ) == binding
    }
}
