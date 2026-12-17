use super::*;
impl NativeBuilder {
    pub(super) fn attach(
        &mut self,
        table: &str,
        owner: &Owner,
        semantic: &GraphNodeRow,
        capture: &Capture,
        syntax_id: &str,
    ) -> Result<(), String> {
        match table {
            "Parameter" => self.edge_if_allowed(
                "HasParameter",
                &owner.node_id,
                &semantic.id,
                "captured_parameter",
                empty_metadata(),
            )?,
            "ReturnType" => self.captured_return(owner, semantic, capture)?,
            "TypeAnnotation" => self.attach_annotation(owner, semantic)?,
            "DocumentationSource" | "DocumentationChunk" => {
                self.document(owner, semantic, syntax_id)?
            }
            _ => {}
        }
        Ok(())
    }
}
