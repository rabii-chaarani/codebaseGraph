//! Full syntax inventories ignore candidate hints and never spool source bytes.
use super::{LanguageProfile, NativeError, NativeSyntaxMaterializationRequest, ProfileSet};
use crate::{
    parser::{grammar_node_types, tree_sitter::fingerprint::compiled},
    source_selection::SourceSelection,
    storage::{
        locks::{file_identity, path_identity, FileIdentity, RootedDirectory},
        syntax::SyntaxInput,
    },
};
use std::{
    collections::{btree_map::Entry, BTreeMap},
    fs::File,
    io::Read,
    path::Path,
    time::SystemTime,
};
use walkdir::WalkDir;

#[cfg(test)]
mod tests;

pub(crate) fn collect(
    request: &NativeSyntaxMaterializationRequest,
) -> Result<Vec<SyntaxInput>, NativeError> {
    collect_report(request, &mut Vec::new())
}
pub(crate) fn collect_report(
    request: &NativeSyntaxMaterializationRequest,
    diagnostics: &mut Vec<String>,
) -> Result<Vec<SyntaxInput>, NativeError> {
    let root = Path::new(&request.source_root);
    let anchor = RootedDirectory::open_readonly_root(root, path_identity(root)?)?;
    let parts = request.excluded_parts.iter().cloned().collect();
    let selection = SourceSelection::new(
        &parts,
        &request.include_patterns,
        &request.exclude_patterns,
        &request.ignore_patterns,
    );
    let mut files = discover(root, &anchor, &selection, diagnostics)?;
    if path_identity(root)? != anchor.identity() {
        return Err(NativeError::SourceChanged {
            path: request.source_root.clone(),
        });
    }
    files.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

fn discover(
    root: &Path,
    anchor: &RootedDirectory,
    selection: &SourceSelection<'_>,
    diagnostics: &mut Vec<String>,
) -> Result<Vec<SyntaxInput>, NativeError> {
    let mut entries = WalkDir::new(root)
        .follow_root_links(false)
        .min_depth(1)
        .into_iter();
    let mut grammars = Grammars::default();
    let mut files = Vec::new();
    while let Some(entry) = entries.next() {
        let entry = entry.map_err(|e| NativeError::InvalidInput(e.to_string()))?;
        if entry.file_type().is_file() {
            files.extend(grammars.input(root, anchor, selection, entry.path(), diagnostics)?);
        } else if entry.file_type().is_dir()
            && !selection.should_descend(&relative(root, entry.path())?)
        {
            entries.skip_current_dir();
        }
    }
    Ok(files)
}

fn relative(root: &Path, path: &Path) -> Result<String, NativeError> {
    let relative = path
        .strip_prefix(root)
        .ok()
        .and_then(Path::to_str)
        .ok_or_else(|| {
            NativeError::InvalidInput(format!("invalid source path: {}", path.display()))
        })?;
    Ok(relative.replace(std::path::MAIN_SEPARATOR, "/"))
}

type Grammar = (LanguageProfile, [u8; 32]);

struct Grammars {
    profiles: ProfileSet,
    active: BTreeMap<String, Grammar>,
}

impl Default for Grammars {
    fn default() -> Self {
        Self {
            profiles: ProfileSet::new(&[]),
            active: BTreeMap::new(),
        }
    }
}

impl Grammars {
    fn input(
        &mut self,
        root: &Path,
        anchor: &RootedDirectory,
        selection: &SourceSelection<'_>,
        file: &Path,
        diagnostics: &mut Vec<String>,
    ) -> Result<Option<SyntaxInput>, NativeError> {
        let path = relative(root, file)?;
        if !selection.includes_file(&path) {
            diagnostics.push(format!("Ignored file: {path}"));
            return Ok(None);
        }
        let Some((profile, fingerprint)) = self.lookup(file)? else {
            diagnostics.push(format!("Skipped file: {path}"));
            return Ok(None);
        };
        let source = read_source(anchor, &path)?;
        Ok(Some(SyntaxInput {
            path,
            source,
            profile,
            fingerprint,
        }))
    }

    fn lookup(&mut self, path: &Path) -> Result<Option<Grammar>, NativeError> {
        let Some(language) = self.profiles.language_for_path(path) else {
            return Ok(None);
        };
        let grammar = match self.active.entry(language) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let Some(profile) = self
                    .profiles
                    .profile_for_language(entry.key())
                    .filter(|p| grammar_node_types(p).is_some())
                else {
                    return Ok(None);
                };
                let profile = profile.clone();
                let fingerprint = compiled(&profile)?;
                entry.insert((profile, fingerprint))
            }
        };
        Ok(Some(grammar.clone()))
    }
}

fn stamp(file: &File) -> Result<(FileIdentity, u64, SystemTime), NativeError> {
    let metadata = file.metadata()?;
    Ok((file_identity(file)?, metadata.len(), metadata.modified()?))
}

fn read_source(anchor: &RootedDirectory, path: &str) -> Result<String, NativeError> {
    // Keep every published source within the confined query reader's bound.
    const LIMIT: u64 = 64 << 20;
    let unavailable = |e| NativeError::InvalidInput(format!("unavailable source {path}: {e}"));
    let file = anchor.source_file(path).map_err(unavailable)?;
    let before = stamp(&file)?;
    let length = before.1;
    if length > LIMIT {
        return Err(NativeError::InvalidInput(format!(
            "source too large: {path}"
        )));
    }
    let mut text = String::with_capacity(length as usize);
    (&file)
        .take(length + 1)
        .read_to_string(&mut text)
        .map_err(unavailable)?;
    let current = anchor.source_file(path).map_err(unavailable)?;
    if text.len() as u64 != length || stamp(&current)? != before {
        return Err(NativeError::SourceChanged { path: path.into() });
    }
    Ok(text)
}
