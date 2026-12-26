use super::HttpServeOptions;
impl Default for HttpServeOptions {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 4321,
        }
    }
}

impl HttpServeOptions {
    pub fn validate(&self) -> Result<(), String> {
        if !is_local_host(&self.host) {
            return Err(
                "remote binding requires a separate approved security change; use localhost only"
                    .to_string(),
            );
        }
        Ok(())
    }
}

pub fn is_local_host(host: &str) -> bool {
    matches!(host, "127.0.0.1" | "localhost" | "::1")
}
