#[derive(Debug)]
pub enum NativeError {
    Io(std::io::Error),
    Json(serde_json::Error),
    Database(String),
    InvalidInput(String),
    SourceChanged { path: String },
    Unsupported(String),
}

pub type MaterializationError = NativeError;

#[path = "error/conversions.rs"]
mod conversions;
#[path = "error/display.rs"]
mod display;
#[cfg(test)]
#[path = "error/tests/mod.rs"]
mod tests;
