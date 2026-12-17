use super::*;

// Keep only the latest frame per phase. Long-running MCP builds stream
// progress separately, so memory stays bounded as file counts grow.
#[derive(Default)]
pub(super) struct Progress(pub(super) BTreeMap<String, ProgressEvent>);
