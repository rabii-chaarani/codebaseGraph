use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn emit_tree_parameters(
        &mut self,
        nodes: &NativeSyntaxArena<'_>,
        function_node: TreeNodeRef<'_>,
        callable: &GraphNodeRow,
    ) -> Result<(), String> {
        for (index, parameter_id) in parameter_child_ids(nodes, function_node)
            .into_iter()
            .enumerate()
        {
            let Some(parameter_node) = nodes.get_node(parameter_id) else {
                continue;
            };
            let mut capture = parameter_capture(parameter_node, self.language.as_str());

            ensure_label(&mut capture.label, index);
            let parameter = self.add_parameter(&capture, callable)?;
            if let Some(annotation) =
                parameter_annotation_capture(nodes, parameter_node, self.language.as_str())
            {
                self.annotate(&annotation, &parameter, "parameter_annotation")?;
            }
        }
        Ok(())
    }
    fn add_parameter(
        &mut self,
        capture: &Capture,
        callable: &GraphNodeRow,
    ) -> Result<GraphNodeRow, String> {
        let syntax_id = self.syntax_capture(capture);
        let parameter = self.semantic_node(
            "Parameter",
            capture,
            &capture.label,
            &callable.id,
            &callable.qualified_name,
            None,
        );
        self.edge_if_allowed(
            "HasParameter",
            &callable.id,
            &parameter.id,
            "callable_parameter",
            empty_metadata(),
        )?;
        self.derived_from(&parameter.id, &syntax_id)?;
        Ok(parameter)
    }
}
pub(super) fn ensure_label(label: &mut String, index: usize) {
    if label.is_empty() {
        *label = format!("param_{index}");
    }
}
