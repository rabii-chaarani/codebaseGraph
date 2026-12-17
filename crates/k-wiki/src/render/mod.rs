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

impl RenderContext {
    fn bundle_items<'a>(&'a self, bundle_id: &str) -> &'a [RelatedContextItem] {
        self.bundle_context
            .get(bundle_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    fn concept_items<'a>(&'a self, bundle_id: &str, concept_id: &str) -> &'a [RelatedContextItem] {
        self.concept_context
            .get(bundle_id)
            .and_then(|entries| entries.get(concept_id))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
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

impl Renderer {
    pub fn new(options: RenderOptions) -> Result<Self, RenderError> {
        let routes = RouteHelper::new(&options.base_path)?;
        Ok(Self { options, routes })
    }

    pub fn routes(&self) -> &RouteHelper {
        &self.routes
    }

    fn render_home_page(
        &self,
        projection: &WikiProjection,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.home();
        let mut bundle_cards = String::new();
        for bundle in &projection.bundles {
            let bundle_route = self.routes.bundle(&bundle.id)?;
            let directory_count = bundle.directories.len();
            let concept_count = bundle.concepts.len();
            let diagnostics_count = bundle.diagnostics.len();
            bundle_cards.push_str(&format!(
                "<article class=\"panel\"><h2><a href=\"{href}\">{title}</a></h2><p class=\"muted\">OKF {version}</p><ul class=\"meta-list\"><li>{directories} directories</li><li>{concepts} concepts</li><li>{diagnostics} diagnostics</li></ul></article>",
                href = escape_html(&bundle_route.route),
                title = escape_html(&bundle.title),
                version = escape_html(&bundle.okf_version),
                directories = directory_count,
                concepts = concept_count,
                diagnostics = diagnostics_count,
            ));
        }

        let main = format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Knowledge Wiki</p><h1>Repository bundles</h1><p>Published from normalized OKF projections with stable routes, sanitized content, and package-owned assets.</p></section><section aria-labelledby=\"bundle-listing\"><h2 id=\"bundle-listing\">Available bundles</h2><div class=\"panel-grid\">{bundle_cards}</div></section>",
            bundle_cards = bundle_cards
        );

        let sidebar = format!(
            "<section class=\"panel\"><h2>Publication</h2><dl class=\"metadata\"><div><dt>Schema</dt><dd>{schema}</dd></div><div><dt>Generated</dt><dd>{generated_at}</dd></div><div><dt>Source revision</dt><dd>{source_revision}</dd></div></dl></section>",
            schema = projection.schema_version,
            generated_at = escape_html(&projection.generated_at),
            source_revision = escape_html(projection.source_revision.as_deref().unwrap_or("unavailable")),
        );

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Home,
            route,
            stylesheet_href,
            title: "Knowledge Wiki".to_owned(),
            description: "Published OKF bundle index".to_owned(),
            breadcrumbs: vec![Breadcrumb::current("Home")],
            page_nav: Vec::new(),
            main,
            sidebar,
            footer: "Static routes and assets are generated without client-side code.".to_owned(),
        }))
    }

    fn render_bundle_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.bundle(&bundle.id)?;
        let root_directory = bundle_index.root_directory();
        let root_body = root_directory
            .map(|directory| self.render_directory_body(bundle, bundle_index, directory))
            .transpose()?
            .unwrap_or_else(String::new);

        let main = format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Bundle</p><h1>{title}</h1><p>{description}</p></section><section aria-labelledby=\"bundle-summary\"><h2 id=\"bundle-summary\">Summary</h2><dl class=\"metadata\"><div><dt>Bundle id</dt><dd><code>{bundle_id}</code></dd></div><div><dt>Root path</dt><dd><code>{root_path}</code></dd></div><div><dt>OKF version</dt><dd>{okf_version}</dd></div><div><dt>Source revision</dt><dd>{source_revision}</dd></div></dl></section>{root_body}<section aria-labelledby=\"bundle-facets\"><h2 id=\"bundle-facets\">Browse by facet</h2><div class=\"panel-grid\">{type_panel}{tag_panel}</div></section>",
            title = escape_html(&bundle.title),
            description = escape_html(root_directory.and_then(|directory| directory.description.as_deref()).unwrap_or("Bundle overview and stable navigation.")),
            bundle_id = escape_html(&bundle.id),
            root_path = escape_html(&bundle.root_path),
            okf_version = escape_html(&bundle.okf_version),
            source_revision = escape_html(bundle.source_revision.as_deref().unwrap_or("unavailable")),
            root_body = root_body,
            type_panel = self.render_facet_panel(bundle, bundle_index, FacetKind::Type)?,
            tag_panel = self.render_facet_panel(bundle, bundle_index, FacetKind::Tag)?,
        );

        let sidebar = format!(
            "{}{}{}",
            render_link_list_panel("Primary routes", &self.bundle_navigation(bundle)?),
            render_related_context_panel("Related graph context", context.bundle_items(&bundle.id)),
            render_link_list_panel(
                "Top concepts",
                &self.bundle_top_concepts(bundle, bundle_index)?
            ),
        );

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Bundle,
            route,
            stylesheet_href,
            title: bundle.title.clone(),
            description: format!("Bundle overview for {}", bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::current(&bundle.title),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Core reading and navigation stay available without JavaScript.".to_owned(),
        }))
    }

    fn render_directory_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        directory: &Directory,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.directory(&bundle.id, &directory.path)?;
        let title = if directory.title.is_empty() {
            directory.path.clone()
        } else {
            directory.title.clone()
        };
        let main = self.render_directory_body(bundle, bundle_index, directory)?;

        let sidebar = format!(
            "{}{}",
            render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?),
            render_related_context_panel("Related graph context", context.bundle_items(&bundle.id)),
        );

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Directory,
            route,
            stylesheet_href,
            title: title.clone(),
            description: directory
                .description
                .clone()
                .unwrap_or_else(|| format!("Directory view for {}", directory.path)),
            breadcrumbs: self.directory_breadcrumbs(bundle, directory)?,
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Directory pages expose authored or synthetic indexes with deterministic hierarchy ordering."
                .to_owned(),
        }))
    }

    fn render_concept_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        concept: &Concept,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.concept(&bundle.id, &concept.id, None)?;
        let rendered_body = self.render_concept_body(bundle, bundle_index, concept)?;
        let citations = render_citations(&concept.citations);
        let backlinks = render_backlinks(bundle, bundle_index, concept, &self.routes)?;
        let source_directory = self
            .routes
            .concept_source_directory(&bundle.id, &concept.id)?;
        let source_context = format!(
            "<section aria-labelledby=\"source-context\"><h2 id=\"source-context\">Source context</h2><dl class=\"metadata\"><div><dt>Source path</dt><dd><code>{source_path}</code></dd></div><div><dt>Browse directory</dt><dd><a href=\"{directory_href}\">{directory_label}</a></dd></div></dl></section>",
            source_path = escape_html(&concept.source_path),
            directory_href = escape_html(&source_directory.route),
            directory_label = escape_html(&display_directory_path(&concept_parent_path(&concept.id))),
        );
        let diagnostics = render_concept_diagnostics(bundle, bundle_index, concept, &self.routes)?;
        let metadata = render_concept_metadata(concept);
        let main = format!(
            "<article><header class=\"hero\"><p class=\"eyebrow\">{concept_type}</p><h1>{title}</h1><p>{description}</p></header>{metadata}<section aria-labelledby=\"concept-body\"><h2 id=\"concept-body\">Body</h2><div class=\"prose\">{body}</div></section>{citations}{backlinks}{source_context}{diagnostics}</article>",
            concept_type = escape_html(&concept.concept_type),
            title = escape_html(concept.display_title()),
            description = escape_html(concept.description.as_deref().unwrap_or("Published concept page.")),
            metadata = metadata,
            body = rendered_body,
            citations = citations,
            backlinks = backlinks,
            source_context = source_context,
            diagnostics = diagnostics,
        );

        let sidebar = format!(
            "{}{}{}",
            render_table_of_contents(&concept.headings),
            render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?),
            render_related_context_panel(
                "Related graph context",
                context.concept_items(&bundle.id, &concept.id),
            ),
        );

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Concept,
            route,
            stylesheet_href,
            title: concept.display_title().to_owned(),
            description: concept
                .description
                .clone()
                .unwrap_or_else(|| format!("Concept page for {}", concept.id)),
            breadcrumbs: self.concept_breadcrumbs(bundle, concept)?,
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Concept pages surface backlinks, citations, diagnostics, and related graph context without inline scripts."
                .to_owned(),
        }))
    }

    fn render_type_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        concept_type: &str,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.type_facet(&bundle.id, concept_type)?;
        let concepts = bundle_index
            .concepts_by_type
            .get(concept_type)
            .cloned()
            .unwrap_or_default();
        let main = format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Type</p><h1>{title}</h1><p>{count} concepts tagged with this type.</p></section>{list}",
            title = escape_html(concept_type),
            count = concepts.len(),
            list = render_concept_cards(bundle, &concepts, &self.routes)?,
        );
        let sidebar = format!(
            "{}{}",
            render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?),
            render_related_context_panel("Related graph context", context.bundle_items(&bundle.id)),
        );

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::TypeFacet,
            route,
            stylesheet_href,
            title: format!("Type: {}", concept_type),
            description: format!("Browse {} concepts in {}", concept_type, bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current(concept_type),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Facet pages keep deterministic concept ordering and stable routes.".to_owned(),
        }))
    }

    fn render_tag_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        tag: &str,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.tag_facet(&bundle.id, tag)?;
        let concepts = bundle_index
            .concepts_by_tag
            .get(tag)
            .cloned()
            .unwrap_or_default();
        let main = format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Tag</p><h1>{title}</h1><p>{count} concepts tagged with this keyword.</p></section>{list}",
            title = escape_html(tag),
            count = concepts.len(),
            list = render_concept_cards(bundle, &concepts, &self.routes)?,
        );
        let sidebar = format!(
            "{}{}",
            render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?),
            render_related_context_panel("Related graph context", context.bundle_items(&bundle.id)),
        );

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::TagFacet,
            route,
            stylesheet_href,
            title: format!("Tag: {}", tag),
            description: format!("Browse #{} concepts in {}", tag, bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current(tag),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Tag routes stay reversible through centralized segment encoding.".to_owned(),
        }))
    }

    fn render_search_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.search(&bundle.id)?;
        let main = format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Search</p><h1>Search {bundle}</h1><p>Server-rendered concept inventory for keyboard-first browsing.</p></section><section aria-labelledby=\"search-form\"><h2 id=\"search-form\">Search form</h2><form class=\"search-form\" action=\"{action}\" method=\"get\"><label for=\"query\">Query</label><input id=\"query\" name=\"q\" type=\"search\" autocomplete=\"off\" placeholder=\"Search title, id, tags, and headings\"><button type=\"submit\">Search</button></form></section>{list}",
            bundle = escape_html(&bundle.title),
            action = escape_html(&route.route),
            list = render_concept_cards(bundle, &bundle_index.sorted_concepts, &self.routes)?,
        );
        let sidebar = render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?);

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Search,
            route,
            stylesheet_href,
            title: format!("Search {}", bundle.title),
            description: format!("Search index for {}", bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current("Search"),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "The search route works as server-rendered navigation even when enhancements are unavailable."
                .to_owned(),
        }))
    }

    fn render_graph_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        context: &RenderContext,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.graph(&bundle.id)?;
        let mut graph_rows = String::new();
        for concept in &bundle_index.sorted_concepts {
            let concept_route = self.routes.concept(&bundle.id, &concept.id, None)?;
            let related = context.concept_items(&bundle.id, &concept.id);
            graph_rows.push_str(&format!(
                "<article class=\"panel\"><h2><a href=\"{href}\">{title}</a></h2><p class=\"muted\">{concept_type}</p><p>{summary}</p>{related}</article>",
                href = escape_html(&concept_route.route),
                title = escape_html(concept.display_title()),
                concept_type = escape_html(&concept.concept_type),
                summary = escape_html(concept.description.as_deref().unwrap_or("No description.")),
                related = render_related_context_inline(related),
            ));
        }
        let main = format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Graph neighborhood</p><h1>{bundle}</h1><p>Related graph context is optional and never blocks core wiki reading.</p></section><section aria-labelledby=\"graph-listing\"><h2 id=\"graph-listing\">Concept neighborhoods</h2><div class=\"panel-grid\">{graph_rows}</div></section>",
            bundle = escape_html(&bundle.title),
            graph_rows = graph_rows
        );
        let sidebar = format!(
            "{}{}",
            render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?),
            render_related_context_panel("Bundle-level context", context.bundle_items(&bundle.id)),
        );

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Graph,
            route,
            stylesheet_href,
            title: format!("Graph neighborhood for {}", bundle.title),
            description: format!("Optional graph context for {}", bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current("Graph neighborhood"),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Graph context stays explicitly bounded and degradable.".to_owned(),
        }))
    }

    fn render_changes_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.changes(&bundle.id)?;
        let mut items = bundle_index.change_entries.clone();
        items.sort_by(|left, right| right.sort_key.cmp(&left.sort_key));

        let mut rows = String::new();
        for item in items {
            rows.push_str(&format!(
                "<li><article><h2>{title}</h2><p class=\"muted\">{date}</p><p>{summary}</p>{link}</article></li>",
                title = escape_html(&item.title),
                date = escape_html(&item.date),
                summary = escape_html(&item.summary),
                link = item
                    .href
                    .map(|href| format!("<p><a href=\"{}\">Open</a></p>", escape_html(&href)))
                    .unwrap_or_default(),
            ));
        }

        let main = format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Recent changes</p><h1>{bundle}</h1><p>Scoped log entries and timestamped concepts sorted newest first.</p></section><section aria-labelledby=\"change-list\"><h2 id=\"change-list\">Published activity</h2><ol class=\"timeline\">{rows}</ol></section>",
            bundle = escape_html(&bundle.title),
            rows = rows
        );
        let sidebar = render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?);

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Changes,
            route,
            stylesheet_href,
            title: format!("Changes for {}", bundle.title),
            description: format!("Recent changes for {}", bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current("Changes"),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Change aggregation stays deterministic across authored logs and timestamped concepts."
                .to_owned(),
        }))
    }

    fn render_diagnostics_page(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        stylesheet_href: &str,
    ) -> Result<RenderedPage, RenderError> {
        let route = self.routes.diagnostics(&bundle.id, None)?;
        let diagnostics = render_bundle_diagnostics(bundle, &bundle_index.diagnostics());
        let main = format!(
            "<section class=\"hero\"><p class=\"eyebrow\">Diagnostics</p><h1>{bundle}</h1><p>Broken links and validation messages remain visible instead of silently failing.</p></section>{table}",
            bundle = escape_html(&bundle.title),
            table = render_diagnostics_table(&diagnostics),
        );
        let sidebar = render_link_list_panel("Bundle routes", &self.bundle_navigation(bundle)?);

        Ok(self.render_layout(RenderLayout {
            kind: RouteKind::Diagnostics,
            route,
            stylesheet_href,
            title: format!("Diagnostics for {}", bundle.title),
            description: format!("Diagnostics and broken links for {}", bundle.title),
            breadcrumbs: vec![
                Breadcrumb::link("Home", &self.routes.home().route),
                Breadcrumb::link(&bundle.title, &self.routes.bundle(&bundle.id)?.route),
                Breadcrumb::current("Diagnostics"),
            ],
            page_nav: self.bundle_navigation(bundle)?,
            main,
            sidebar,
            footer: "Unsafe or unresolved links point here through stable diagnostic anchors."
                .to_owned(),
        }))
    }

    fn render_directory_body(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        directory: &Directory,
    ) -> Result<String, RenderError> {
        let body = sanitize_markdown(&directory.body_markdown, &HashMap::new(), &[])?;
        let mut sections = String::new();
        sections.push_str(&format!(
            "<section aria-labelledby=\"directory-body\"><h2 id=\"directory-body\">Overview</h2><div class=\"prose\">{body}</div></section>",
            body = body
        ));

        let mut child_links = Vec::new();
        for child in &directory.child_directories {
            let route = self.routes.directory(&bundle.id, child)?;
            let label = bundle_index
                .directories
                .get(child.as_str())
                .map(|directory| {
                    if directory.title.is_empty() {
                        child.as_str()
                    } else {
                        directory.title.as_str()
                    }
                })
                .unwrap_or(child.as_str());
            child_links.push(LinkItem::new(label, &route.route));
        }
        sections.push_str(&render_link_list_panel("Child directories", &child_links));

        let concepts = directory
            .concept_ids
            .iter()
            .filter_map(|concept_id| bundle_index.concepts.get(concept_id.as_str()).copied())
            .collect::<Vec<_>>();
        sections.push_str(&render_concept_cards(bundle, &concepts, &self.routes)?);

        if !directory.log_entries.is_empty() {
            sections.push_str(&render_directory_log_entries(
                &directory.log_entries,
                &self.routes,
                bundle,
            )?);
        }

        Ok(sections)
    }

    fn render_concept_body(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        concept: &Concept,
    ) -> Result<String, RenderError> {
        let diagnostics_route = self.routes.diagnostics(&bundle.id, None)?;
        let mut link_targets = HashMap::new();
        for link in &concept.outbound_links {
            let target = match link.status {
                LinkStatus::External => LinkTarget::href(link.raw_href.clone()),
                LinkStatus::Resolved => {
                    let href = self.resolve_internal_link(bundle, bundle_index, concept, link)?;
                    LinkTarget::href(href)
                }
                LinkStatus::Broken | LinkStatus::Rejected => LinkTarget::href(format!(
                    "{}#{}",
                    diagnostics_route.route,
                    broken_link_anchor(&concept.id, &link.raw_href)
                )),
            };
            link_targets.insert(link.raw_href.clone(), target);
        }

        sanitize_markdown(&concept.body_markdown, &link_targets, &concept.headings)
    }

    fn resolve_internal_link(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        concept: &Concept,
        link: &Link,
    ) -> Result<String, RenderError> {
        let Some(target_id) = link.normalized_target_id.as_deref() else {
            let current = self
                .routes
                .concept(&bundle.id, &concept.id, link.fragment.as_deref())?;
            return Ok(current.route);
        };

        let diagnostics_route = self.routes.diagnostics(&bundle.id, None)?;
        let target_concept = match bundle_index.concepts.get(target_id) {
            Some(target) => *target,
            None => {
                return Ok(format!(
                    "{}#{}",
                    diagnostics_route.route,
                    broken_link_anchor(&concept.id, &link.raw_href)
                ))
            }
        };

        if let Some(fragment) = link.fragment.as_deref() {
            let fragment_exists = target_concept
                .headings
                .iter()
                .any(|heading| heading.id == fragment);
            if !fragment_exists {
                return Ok(format!(
                    "{}#{}",
                    diagnostics_route.route,
                    broken_link_anchor(&concept.id, &link.raw_href)
                ));
            }
        }

        Ok(self
            .routes
            .concept(&bundle.id, target_id, link.fragment.as_deref())?
            .route)
    }

    fn render_facet_panel(
        &self,
        bundle: &Bundle,
        bundle_index: &BundleIndex<'_>,
        facet_kind: FacetKind,
    ) -> Result<String, RenderError> {
        let mut items = Vec::new();
        match facet_kind {
            FacetKind::Type => {
                for value in &bundle_index.types {
                    items.push(LinkItem::new(
                        *value,
                        &self.routes.type_facet(&bundle.id, value)?.route,
                    ));
                }
                Ok(render_link_list_panel("Types", &items))
            }
            FacetKind::Tag => {
                for value in &bundle_index.tags {
                    items.push(LinkItem::new(
                        *value,
                        &self.routes.tag_facet(&bundle.id, value)?.route,
                    ));
                }
                Ok(render_link_list_panel("Tags", &items))
            }
        }
    }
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

impl<'a> BundleIndex<'a> {
    fn root_directory(&self) -> Option<&'a Directory> {
        self.directories.get("").copied()
    }

    fn diagnostics(&self) -> Vec<RenderedDiagnostic> {
        self.derived_diagnostics.clone()
    }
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

impl Breadcrumb {
    fn link(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: Some(href.into()),
        }
    }

    fn current(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
        }
    }
}

#[derive(Clone, Debug)]
struct LinkItem {
    label: String,
    href: String,
}

impl LinkItem {
    fn new(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
        }
    }
}

#[derive(Clone, Debug)]
struct LinkTarget {
    href: String,
}

impl LinkTarget {
    fn href(href: impl Into<String>) -> Self {
        Self { href: href.into() }
    }
}

#[derive(Debug)]
pub struct RenderError {
    message: String,
}

impl RenderError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    fn io(error: std::io::Error) -> Self {
        Self::new(format!("renderer I/O failed: {error}"))
    }

    fn serde(error: serde_json::Error) -> Self {
        Self::new(format!("renderer serialization failed: {error}"))
    }
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for RenderError {}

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
mod bundle_index;
mod changes;
mod link_warnings;
#[cfg(test)]
mod tests;
