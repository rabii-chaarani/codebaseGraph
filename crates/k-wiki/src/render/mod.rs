//! Secure static and server-side rendering.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fmt, fs,
    path::{Component, Path, PathBuf},
};

use ammonia::{Builder as HtmlSanitizer, UrlRelative};
use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag};
use serde::{Deserialize, Serialize};

use crate::{
    diagnostic::{Diagnostic, DiagnosticSeverity},
    model::{
        Bundle, Citation, Concept, Directory, Heading, Link, LinkStatus, LogEntry, WikiProjection,
    },
};

const PAGE_TEMPLATE: &str = include_str!("../../templates/page.html");
const WIKI_STYLESHEET: &str = include_str!("../../assets/wiki.css");
const ROUTE_MANIFEST_PATH: &str = "_k-wiki/routes.json";
const STYLESHEET_PATH: &str = "assets/wiki.css";

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct RenderOptions {
    pub base_path: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct RelatedContextItem {
    pub kind: String,
    pub title: String,
    pub summary: String,
    pub href: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct RenderContext {
    pub bundle_context: BTreeMap<String, Vec<RelatedContextItem>>,
    pub concept_context: BTreeMap<String, BTreeMap<String, Vec<RelatedContextItem>>>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteKind {
    Home,
    Bundle,
    Directory,
    Concept,
    TypeFacet,
    TagFacet,
    Search,
    Graph,
    Changes,
    Diagnostics,
    Asset,
    Manifest,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RouteTarget {
    pub route: String,
    pub output_path: PathBuf,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ManifestEntry {
    pub kind: RouteKind,
    pub route: String,
    pub output_path: String,
    pub title: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct RouteManifest {
    pub entries: Vec<ManifestEntry>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RenderedPage {
    pub kind: RouteKind,
    pub title: String,
    pub route: String,
    pub output_path: PathBuf,
    pub html: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RenderedAsset {
    pub route: String,
    pub output_path: PathBuf,
    pub content_type: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct RenderSite {
    pub pages: Vec<RenderedPage>,
    pub assets: Vec<RenderedAsset>,
    pub manifest: RouteManifest,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteHelper {
    base_segments: Vec<String>,
}

#[derive(Debug)]
pub struct Renderer {
    options: RenderOptions,
    routes: RouteHelper,
}

#[derive(Clone, Copy)]
enum FacetKind {
    Type,
    Tag,
}

struct RenderLayout<'a> {
    kind: RouteKind,
    route: RouteTarget,
    stylesheet_href: &'a str,
    title: String,
    description: String,
    breadcrumbs: Vec<Breadcrumb>,
    page_nav: Vec<LinkItem>,
    main: String,
    sidebar: String,
    footer: String,
}

#[derive(Clone, Debug, Default)]
struct BundleIndex<'a> {
    directories: BTreeMap<&'a str, &'a Directory>,
    concepts: BTreeMap<&'a str, &'a Concept>,
    sorted_concepts: Vec<&'a Concept>,
    concepts_by_type: BTreeMap<&'a str, Vec<&'a Concept>>,
    concepts_by_tag: BTreeMap<&'a str, Vec<&'a Concept>>,
    types: BTreeSet<&'a str>,
    tags: BTreeSet<&'a str>,
    change_entries: Vec<ChangeEntry>,
    derived_diagnostics: Vec<RenderedDiagnostic>,
}

#[derive(Clone, Debug)]
struct ChangeEntry {
    sort_key: String,
    date: String,
    title: String,
    summary: String,
    href: Option<String>,
}

#[derive(Clone, Debug)]
struct RenderedDiagnostic {
    anchor: String,
    severity: DiagnosticSeverity,
    code: String,
    source_path: String,
    line: Option<usize>,
    message: String,
}

#[derive(Clone, Debug)]
struct Breadcrumb {
    label: String,
    href: Option<String>,
}

#[derive(Clone, Debug)]
struct LinkItem {
    label: String,
    href: String,
}

#[derive(Clone, Debug)]
struct LinkTarget {
    href: String,
}

#[derive(Debug)]
pub struct RenderError {
    message: String,
}

mod containment;
use containment::*;
mod paths;
use paths::*;
mod encode;
use encode::*;
mod decode;
use decode::*;
mod segments;
use segments::*;
mod escape;
use escape::*;
mod hex;
use hex::*;
mod asset_target;
mod assets;
mod concept_routes;
mod facets;
mod markdown;
mod output;
mod routes;
mod sections;
mod targets;
use markdown::*;
mod policy;
use policy::clean_html;
mod metadata;
use metadata::*;
mod references;
use references::*;
mod issues;
use issues::*;
mod sections_html;
use sections_html::*;
mod links;
use links::*;
mod related;
use related::*;
mod cards;
use cards::*;
mod log;
use log::*;
mod diagnostic_table;
use diagnostic_table::*;
mod anchors;
use anchors::*;
mod diagnostics;
use diagnostics::*;
mod append_bundle;
mod append_content;
mod append_facets;
mod append_sections;
mod breadcrumbs;
mod layout;
mod manifest;
mod navigation;
mod site;
use manifest::*;
mod article;
mod bundle_index;
mod bundle_page;
mod changes;
mod changes_page;
mod children;
mod concept_body;
mod concept_page;
mod context;
mod diagnostics_page;
mod directory_body;
mod directory_page;
mod error;
mod facet_panel;
mod graph_page;
mod home_page;
mod internal_links;
mod labels;
mod link_warnings;
mod renderer;
mod search_page;
mod tag_page;
#[cfg(test)]
mod tests;
mod type_page;
