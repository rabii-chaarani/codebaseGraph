use super::*;
impl CodebaseGraphApi<ApiCore> {
    pub fn operation_descriptors(&self) -> Vec<OperationDescriptor> {
        self.core.operations()
    }

    pub fn resolve_mcp_operation(&self, tool_name: &str) -> Option<OperationDescriptor> {
        self.core.resolve_mcp_operation(tool_name)
    }

    pub(crate) fn latest_mcp_protocol_version() -> &'static str {
        "2025-11-25"
    }
}
