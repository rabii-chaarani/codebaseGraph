use super::*;
pub(in crate::api::core) fn build_registry(
    descriptors: impl IntoIterator<Item = OperationDescriptor>,
) -> OperationRegistry {
    let mut by_id = BTreeMap::new();
    for descriptor in descriptors {
        let handler = resolve::handler(descriptor.id);
        validate(&descriptor);
        if by_id
            .insert(
                descriptor.id,
                RegisteredOperation {
                    descriptor,
                    handler,
                },
            )
            .is_some()
        {
            panic!("duplicate operation registration: {}", descriptor.id);
        }
    }
    OperationRegistry { operations: by_id }
}
pub(in crate::api::core) fn validate(descriptor: &OperationDescriptor) {
    assert!(
        !descriptor.supported_outputs.is_empty(),
        "operation {} must expose at least one output format",
        descriptor.id
    );
    assert_eq!(
        descriptor.surfaces.contains(&"mcp"),
        descriptor.mcp_tool_name.is_some(),
        "operation {} has inconsistent MCP exposure",
        descriptor.id
    );
}
