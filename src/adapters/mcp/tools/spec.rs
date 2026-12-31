use super::*;
pub(in crate::adapters) fn generate_mcp_specs() -> Result<serde_json::Value, String> {
    let tools = CodebaseGraphApi::new()
        .operation_descriptors()
        .into_iter()
        .filter(|operation| operation.surfaces.contains(&"mcp"))
        .filter_map(operation_spec_from_descriptor)
        .collect::<Vec<_>>();
    Ok(json!({"tools": tools}))
}

fn operation_spec_from_descriptor(descriptor: OperationDescriptor) -> Option<serde_json::Value> {
    let name = descriptor.mcp_tool_name?;
    let properties = (descriptor.request_schema)();
    let mut property_map: Map<String, serde_json::Value> =
        properties.as_object().cloned().unwrap_or_default();
    property_map.insert(
        "output_format".to_string(),
        json!({"type":"string","enum":["json","block"],"default":"block"}),
    );
    property_map.insert(
        "include_structured_content".to_string(),
        json!({"type":"boolean","default":false,"description":"Include the MCP structuredContent payload alongside the text result."}),
    );

    Some(json!({
        "name": name,
        "description": descriptor.summary,
        "inputSchema": {
            "type": "object",
            "additionalProperties": false,
            "properties": property_map,
            "required": descriptor.required_fields(),
        },
    }))
}

#[cfg(test)]
#[test]
fn sdk_preserves_tool_catalog() {
    let catalog = generate_mcp_specs().unwrap();
    let sdk: rmcp::model::ListToolsResult = serde_json::from_value(catalog.clone()).unwrap();
    assert_eq!(sdk.tools.len(), 10);
    assert_eq!(serde_json::to_value(sdk).unwrap(), catalog);
}
