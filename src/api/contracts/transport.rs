use super::*;
impl McpTransport {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "stdio" => Ok(Self::Stdio),
            "http-daemon" => Ok(Self::HttpDaemon),
            _ => Err("MCP transport must be auto, stdio, or http-daemon".to_string()),
        }
    }

    pub fn resolved(self) -> Self {
        match self {
            Self::Auto => Self::HttpDaemon,
            transport => transport,
        }
    }
}
