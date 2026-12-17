use super::*;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "transport", rename_all = "snake_case")]
pub enum McpEndpointDescriptor {
    Stdio {
        command: String,
        args: Vec<String>,
        #[serde(default)]
        env: BTreeMap<String, String>,
    },
    StreamableHttp {
        url: String,
        #[serde(default)]
        headers: BTreeMap<String, String>,
    },
}

impl McpServerDescriptor {
    pub fn endpoint(&self, transport: McpTransport) -> Result<McpEndpointDescriptor, String> {
        match transport.resolved() {
            McpTransport::Stdio => Ok(McpEndpointDescriptor::Stdio {
                command: self.command.clone(),
                args: self.args.clone(),
                env: BTreeMap::new(),
            }),
            McpTransport::HttpDaemon => {
                let url = self
                    .manual_http_metadata
                    .as_ref()
                    .and_then(|metadata| metadata.get("url"))
                    .and_then(serde_json::Value::as_str)
                    .filter(|url| !url.trim().is_empty())
                    .ok_or_else(|| {
                        "setup config does not define a managed MCP HTTP endpoint".to_string()
                    })?;
                Ok(McpEndpointDescriptor::StreamableHttp {
                    url: url.to_string(),
                    headers: BTreeMap::new(),
                })
            }
            McpTransport::Auto => unreachable!("MCP transport was resolved"),
        }
    }
}
