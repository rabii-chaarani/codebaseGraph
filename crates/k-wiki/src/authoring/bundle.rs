use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
    sync::RwLock,
};

use yaml_serde::Value as YamlValue;

use super::{page::*, write::*};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoryRoot {
    pub id: String,
    pub root_path: PathBuf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BundleRoot {
    pub id: String,
    pub repository_id: String,
    pub root_path: PathBuf,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AuthoringConfig {
    pub repositories: Vec<RepositoryRoot>,
    pub bundles: Vec<BundleRoot>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ResolvedRepositoryRoot {
    id: String,
    root_path: PathBuf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ResolvedBundleRoot {
    id: String,
    repository_id: String,
    root_path: PathBuf,
    bundle_path: String,
}

#[derive(Debug)]
pub struct AuthoringService<V, R> {
    repositories: BTreeMap<String, ResolvedRepositoryRoot>,
    bundles: RwLock<BTreeMap<String, ResolvedBundleRoot>>,
    validator: V,
    refresh_notifier: R,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ResolvedPageTarget {
    absolute_path: PathBuf,
    display_path: String,
}
mod containment;
mod directory;
mod names;
mod repositories;
mod roots;
mod segments;
mod symlink;
mod target;
use containment::resolve_path_within_root;
use directory::canonicalize_existing_directory;
use repositories::resolve_repositories;
use roots::resolve_bundles;
use segments::normalize_directory_path;
use target::resolve_page_target;

mod content;
mod create;
mod existing;
mod frontmatter;
mod index;
mod pages;
mod registry;

mod populate;
#[cfg(test)]
mod tests;
mod validation;
