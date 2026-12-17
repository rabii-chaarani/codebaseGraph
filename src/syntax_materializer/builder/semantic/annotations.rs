use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn emit_type_annotation_capture(
        &mut self,
        capture: &Capture,
        owner_id: &str,
        owner_qualified_name: &str,
    ) -> Result<GraphNodeRow, String> {
        let syntax_id = self.syntax_capture(capture);
        let type_node = self.semantic_node(
            "TypeAnnotation",
            capture,
            &capture.label,
            owner_id,
            owner_qualified_name,
            None,
        );
        self.emit_reference_edges(&type_node, &type_node.label, "type_annotation")?;
        self.derived_from(&type_node.id, &syntax_id)?;
        Ok(type_node)
    }

    pub(in crate::syntax_materializer) fn emit_type_annotation_label(
        &mut self,
        label: &str,
        source_capture: &Capture,
        owner_id: &str,
        owner_qualified_name: &str,
    ) -> Result<GraphNodeRow, String> {
        let capture = Capture {
            capture_name: "type.annotation".to_string(),
            node_type: "type".to_string(),
            label: label.to_string(),
            text: label.to_string(),
            line_start: source_capture.line_start,
            line_end: source_capture.line_end,
            byte_start: source_capture.byte_start,
            byte_end: source_capture.byte_end,
            fields: Vec::new(),
        };

        self.emit_type_annotation_capture(&capture, owner_id, owner_qualified_name)
    }
    pub(super) fn annotate(
        &mut self,
        capture: &Capture,
        node: &GraphNodeRow,
        kind: &str,
    ) -> Result<(), String> {
        let annotation =
            self.emit_type_annotation_capture(capture, &node.id, &node.qualified_name)?;
        self.edge_if_allowed(
            "HasTypeAnnotation",
            &node.id,
            &annotation.id,
            kind,
            empty_metadata(),
        )
    }
}
