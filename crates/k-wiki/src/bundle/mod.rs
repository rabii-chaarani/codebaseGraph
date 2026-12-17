//! OKF bundle discovery and document parsing.

use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

use serde_json::Value as JsonValue;
use walkdir::WalkDir;
use yaml_serde::Value as YamlValue;

use crate::diagnostic::Diagnostic;
use crate::source_document::{io_error_category, split_frontmatter, yaml_error_message};

const ROOT_INDEX_PATH: &str = "index.md";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadedBundle {
    pub id: String,
    pub root_path: PathBuf,
    pub title: Option<String>,
    pub okf_version: Option<String>,
    pub entries: Vec<BundleEntry>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BundleEntry {
    pub source_path: String,
    pub kind: BundleEntryKind,
    pub document: BundleDocument,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BundleEntryKind {
    Concept,
    Index,
    Log,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BundleDocument {
    pub has_frontmatter: bool,
    pub frontmatter_state: FrontmatterState,
    pub body_markdown: String,
    pub body_start_line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FrontmatterState {
    Absent,
    Invalid,
    Parsed(Box<DocumentFrontmatter>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentFrontmatter {
    pub fields: StandardFrontmatter,
    pub extensions: BTreeMap<String, JsonValue>,
    pub key_lines: BTreeMap<String, usize>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StandardFrontmatter {
    pub type_name: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub resource: Option<String>,
    pub tags: Vec<String>,
    pub timestamp: Option<String>,
    pub okf_version: Option<String>,
}

pub fn discover_bundles<I, P>(roots: I) -> io::Result<Vec<LoadedBundle>>
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    let mut bundles = roots
        .into_iter()
        .map(load_bundle)
        .collect::<io::Result<Vec<_>>>()?;
    bundles.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(bundles)
}

pub fn load_bundle(root: impl AsRef<Path>) -> io::Result<LoadedBundle> {
    let root = root.as_ref();
    let mut bundle = empty(resolve(root)?);
    let entries = WalkDir::new(&bundle.root_path)
        .follow_links(false)
        .sort_by_file_name();
    for entry in entries {
        let result = match entry {
            Ok(entry) => visit(&mut bundle, entry),
            Err(e) => Err(walk_error(&bundle.root_path, e)),
        };
        if let Err(d) = result {
            bundle.diagnostics.push(d);
        }
    }
    bundle
        .entries
        .sort_by(|left, right| left.source_path.cmp(&right.source_path));
    bundle.diagnostics.sort_by(diagnostic_order);
    if bundle.title.is_none() {
        bundle.title = Some(bundle.id.clone());
    }

    Ok(bundle)
}

mod root;
use root::*;
mod walk;
use walk::*;
mod symlinks;
use symlinks::*;
mod read;
use read::*;
mod entry;
use entry::*;
mod order;
use order::*;
mod document;
use document::*;
mod state;
use state::*;
mod mapping;
use mapping::*;
mod fields;
use fields::*;
mod strings;
use strings::*;
mod tags;
use tags::*;
mod extensions;
use extensions::*;
mod objects;
use objects::*;
mod keys;
use keys::*;
mod kind;
use kind::*;
mod accessors;
#[cfg(test)]
mod tests;
