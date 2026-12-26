mod captures;
mod catalog;
mod documents;
mod lookup;
mod systems;
#[cfg(test)]
mod tests;
mod web;

use crate::protocol::{CaptureMapping, LanguageProfile};
use std::collections::BTreeMap;

#[derive(Debug)]
pub(crate) struct ProfileSet {
    by_language: BTreeMap<String, LanguageProfile>,
    suffix_to_language: BTreeMap<String, String>,
}

pub(crate) fn built_in_profiles() -> Vec<LanguageProfile> {
    vec![
        documents::python(),
        documents::markdown(),
        web::css(),
        web::typescript(),
        web::tsx(),
        web::javascript(),
        web::html(),
        systems::webassembly(),
        systems::rust(),
        systems::go(),
        systems::c(),
        systems::cpp(),
        systems::fortran(),
    ]
}

#[cfg(test)]
pub(crate) fn test_rust_profile(relations: Vec<String>) -> LanguageProfile {
    let mut mapping = captures::mapping("definition.function", &["function_item"], "Function");
    mapping.relation_types = relations;
    LanguageProfile {
        capture_mappings: vec![mapping],
        ..systems::rust()
    }
}
