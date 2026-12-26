//! Deterministic OKF projection compilation.

use std::collections::{BTreeMap, BTreeSet};

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use serde_json::Value;

use crate::{
    diagnostic::Diagnostic,
    model::{
        Bundle, Citation, Concept, Directory, Heading, IndexSource, Link, LinkStatus, LogEntry,
        WikiProjection,
    },
};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CompileRequest {
    pub generated_at: String,
    pub source_revision: Option<String>,
    pub bundles: Vec<SourceBundle>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SourceBundle {
    pub id: String,
    pub root_path: String,
    pub okf_version: String,
    pub title: String,
    pub source_revision: Option<String>,
    pub documents: Vec<SourceDocument>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SourceDocument {
    pub path: String,
    pub kind: SourceDocumentKind,
    pub title: Option<String>,
    pub description: Option<String>,
    pub concept_type: Option<String>,
    pub resource: Option<String>,
    pub tags: Vec<String>,
    pub timestamp: Option<String>,
    pub extensions: BTreeMap<String, Value>,
    pub body_markdown: String,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SourceDocumentKind {
    #[default]
    Concept,
    Index,
    Log,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RouteKind {
    Concept,
    Directory,
}

pub fn compile_projection(request: CompileRequest) -> WikiProjection {
    let mut projection = WikiProjection::new(request.generated_at, request.source_revision);
    projection.bundles = request.bundles.into_iter().map(compile_bundle).collect();
    projection.normalize();
    projection
}

pub fn compile_bundle(source: SourceBundle) -> Bundle {
    let SourceBundle {
        id,
        root_path,
        okf_version,
        title,
        source_revision,
        documents,
    } = source;
    let mut bundle = Bundle {
        id,
        root_path,
        okf_version,
        title,
        source_revision,
        ..Bundle::default()
    };
    let mut draft = Draft::default();
    draft.directories.entry(String::new()).or_default();
    for document in documents {
        draft.add(&mut bundle, document);
    }
    draft.finish(bundle)
}
pub fn concept_route_id(bundle_id: &str, concept_id: &str) -> String {
    format!("bundle:{bundle_id}:concept:{concept_id}")
}

pub fn directory_route_id(bundle_id: &str, directory_path: &str) -> String {
    if directory_path.is_empty() {
        format!("bundle:{bundle_id}:directory:/")
    } else {
        format!("bundle:{bundle_id}:directory:{directory_path}")
    }
}

#[derive(Clone, Debug, Default)]
struct DirectoryDraft {
    title: Option<String>,
    description: Option<String>,
    index_source: IndexSource,
    body_markdown: String,
    child_directories: BTreeSet<String>,
    concept_ids: BTreeSet<String>,
    log_entries: Vec<LogEntry>,
}

#[derive(Clone, Debug, Default)]
struct ParsedMarkdown {
    headings: Vec<Heading>,
    fragments: BTreeSet<String>,
    links: Vec<ParsedLink>,
    citations: Vec<Citation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ParsedLink {
    raw_href: String,
    fragment: Option<String>,
    context: Option<String>,
    line: Option<usize>,
}

#[derive(Clone, Debug)]
struct LogSource {
    scope_path: String,
    source_path: String,
    body_markdown: String,
}

#[derive(Clone, Debug)]
enum ResolvedTarget {
    Concept {
        concept_id: String,
        route_id: String,
    },
    Directory {
        route_id: String,
    },
}

#[derive(Clone, Debug)]
enum LinkResolution {
    Resolved(ResolvedTarget),
    Broken {
        target: Option<ResolvedTarget>,
        message: String,
    },
    Rejected {
        message: String,
    },
    External,
}

#[derive(Clone, Debug)]
struct LinkCapture {
    raw_href: String,
    context: String,
    line: Option<usize>,
}

#[derive(Default)]
struct Draft {
    directories: BTreeMap<String, DirectoryDraft>,
    concept_links: BTreeMap<String, Vec<ParsedLink>>,
    concept_fragments: BTreeMap<String, BTreeSet<String>>,
    logs: Vec<LogSource>,
}
struct LinkIndex<'a> {
    bundle_id: &'a str,
    concept_ids: &'a BTreeSet<String>,
    directory_paths: &'a BTreeSet<String>,
    concept_fragments: &'a BTreeMap<String, BTreeSet<String>>,
    directory_fragments: &'a BTreeMap<String, BTreeSet<String>>,
}

#[derive(Clone, Debug)]
enum ResolvePathError {
    Traversal,
    Broken {
        target: Option<ResolvedTarget>,
        message: String,
    },
}

#[derive(Default)]
struct Capture {
    parsed: ParsedMarkdown,
    counts: BTreeMap<String, usize>,
    heading: Option<(u8, String)>,
    link: Option<LinkCapture>,
}
mod tree;
use tree::*;
mod titles;
use titles::*;
mod paths;
use paths::*;
mod targets;
use targets::*;
mod slug;
use slug::*;
mod context;
use context::*;
mod levels;
use levels::*;
mod schemes;
use schemes::*;
mod dates;
use dates::*;
mod routes;
use routes::*;
mod directories;
use directories::*;
mod logs;
use logs::*;
mod directory_body;
use directory_body::*;
mod concept_list;
use concept_list::*;
mod list;
use list::*;
mod markers;
use markers::*;
mod heading_line;
use heading_line::*;
mod hrefs;
use hrefs::*;
mod markdown;
use markdown::*;
mod capture;
mod citations;
use citations::*;
mod log_entries;
use log_entries::*;
mod log_fields;
use log_fields::*;
mod resolution;
use resolution::*;
mod lookup;
use lookup::*;
mod link_routes;
use link_routes::*;
mod link_policy;
use link_policy::*;
mod fragments;
use fragments::*;
mod resolve;
use resolve::*;
mod edges;
use edges::*;
mod outbound;
use outbound::*;
mod outcome;
use outcome::*;
mod concept;
mod constructors;
mod conversion;
mod documents;
mod finish;
#[cfg(test)]
mod tests;
