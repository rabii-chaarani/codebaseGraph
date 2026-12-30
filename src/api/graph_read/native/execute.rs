use super::*;
pub(super) struct Run<'a> {
    request: SyntaxQuery<'a>,
    control: Control<'a>,
    pattern: Pattern,
    output: SyntaxQueryResults,
    checked: Vec<(String, [u8; 32])>,
    found: bool,
    remaining: usize,
}
impl<'a> Run<'a> {
    pub fn new(request: SyntaxQuery<'a>, control: Control<'a>, pattern: Pattern) -> Self {
        Self {
            request,
            control,
            pattern,
            output: SyntaxQueryResults::default(),
            checked: Vec::new(),
            found: false,
            remaining: 65536,
        }
    }
    pub fn visit(
        &mut self,
        session: &mut SyntaxQuerySession<'_>,
        file: IndexedFile<'_>,
    ) -> Result<()> {
        self.control.check()?;
        if self.request.path.is_some_and(|p| p != file.path) {
            return Ok(());
        }
        self.found = true;
        if syntax_grammar(file.profile)?.0 != self.request.language {
            return Ok(());
        }
        if file.fingerprint != self.request.fingerprint {
            self.output
                .issues
                .insert(file.path.into(), QueryIssue::Incompatible);
            return Ok(());
        }
        let Some(bytes) = self.read(&session.sources, file.path, file.source)? else {
            return Ok(());
        };
        self.checked.push((file.path.into(), file.source));
        self.query(session, file, &bytes)
    }
    fn read(&mut self, sources: &Sources, path: &str, hash: [u8; 32]) -> Result<Option<Vec<u8>>> {
        let result = sources.verified(path, hash, || self.control.stopped());
        self.control.check()?;
        let issue = match result {
            Ok(Some(bytes)) => return Ok(Some(bytes)),
            Ok(None) => QueryIssue::Changed,
            Err(_) => QueryIssue::Unavailable,
        };
        self.output.issues.insert(path.into(), issue);
        Ok(None)
    }
    fn query(
        &mut self,
        session: &mut SyntaxQuerySession<'_>,
        file: IndexedFile<'_>,
        bytes: &[u8],
    ) -> Result<()> {
        let indexed = session.snapshot.tree(file.path)?;
        let tree = session
            .cache
            .tree(file.key, &self.pattern, bytes, &self.control)?;
        let limit = self.request.limit - self.output.matches.len();
        let batch = self
            .pattern
            .run(&tree, bytes, limit, self.remaining, &self.control)?;
        self.output.truncated |= batch.truncated;
        if batch.overflow {
            self.output
                .issues
                .insert(file.path.into(), QueryIssue::MatchLimit);
        }
        for group in batch.groups {
            self.remaining -= group.captures.len();
            self.output.matches.push(SyntaxMatch::bind(
                file,
                self.request.language,
                &indexed,
                group,
            )?);
        }
        Ok(())
    }
    pub fn finish(mut self, sources: &Sources) -> Result<SyntaxQueryResults> {
        if let Some(path) = self.request.path.filter(|_| !self.found) {
            self.output
                .issues
                .insert(path.into(), QueryIssue::Unavailable);
        }
        for (path, hash) in std::mem::take(&mut self.checked) {
            self.read(sources, &path, hash)?;
        }
        self.output.matches.retain(|m| {
            matches!(
                self.output.issues.get(&m.path),
                None | Some(QueryIssue::MatchLimit)
            )
        });
        self.output.complete = !self.output.truncated && self.output.issues.is_empty();
        self.control.check()?;
        Ok(self.output)
    }
}
