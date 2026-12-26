use super::*;
impl TreeNodeRef<'_> {
    pub(in crate::syntax_materializer) fn node_type(&self) -> &str {
        &self.node.node_type
    }

    pub(in crate::syntax_materializer) fn text(&self) -> &str {
        &self.node.text
    }

    pub(in crate::syntax_materializer) fn line_start(&self) -> Option<i64> {
        self.node.span.line_start
    }

    pub(in crate::syntax_materializer) fn line_end(&self) -> Option<i64> {
        self.node.span.line_end
    }

    pub(in crate::syntax_materializer) fn byte_start(&self) -> Option<i64> {
        self.node.span.byte_start
    }

    pub(in crate::syntax_materializer) fn byte_end(&self) -> Option<i64> {
        self.node.span.byte_end
    }
}
