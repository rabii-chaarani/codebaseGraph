mod annotations;
mod assignment;
mod attach;
mod calls;
mod declare;
mod dependency;
mod details;
mod imports;
mod metadata;
mod parameters;
mod reference;
mod resolve;
mod returns;
mod simple;
mod target;
mod type_link;
mod value;
use crate::syntax_materializer::*;
use serde_json::Value;

impl NativeBuilder {
    pub(in crate::syntax_materializer) fn owned_semantic_node(
        &mut self,
        table: &str,
        capture: &Capture,
        owner: &Owner,
    ) -> Result<GraphNodeRow, String> {
        let semantic = self.semantic_node(
            table,
            capture,
            &capture.label,
            &owner.node_id,
            &owner.qualified_name,
            None,
        );
        self.connect_owner(owner, &semantic)?;

        Ok(semantic)
    }
}

#[cfg(test)]
#[test]
fn assignment_labels_are_language_specific() {
    assert_eq!(assignment::label("python", "x"), "Assignment");
    assert_eq!(assignment::label("rust", "x"), "x");
}

#[cfg(test)]
#[test]
fn unnamed_parameters_use_position() {
    let mut label = String::new();
    parameters::ensure_label(&mut label, 2);
    assert_eq!(label, "param_2");
}

#[cfg(test)]
#[test]
fn unknown_import_owners_use_scope() {
    let owner = Owner {
        node_id: "node".into(),
        scope_id: "scope".into(),
        table: "Expression".into(),
        qualified_name: String::new(),
    };
    assert_eq!(imports::source(&owner), "scope");
}

#[cfg(test)]
#[test]
fn reference_metadata_records_the_original_label() {
    let data = reference::properties("module.f");
    assert_eq!(data["label"], "module.f");
    assert_eq!(data["resolver"], "label");
}
