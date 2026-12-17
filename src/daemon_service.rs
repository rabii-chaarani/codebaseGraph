//! Process-lifetime service boundary for the repository-scoped MCP daemon.
//!
//! Lifecycle and command adapters depend on this neutral boundary instead of
//! importing each other. The HTTP implementation remains an MCP transport
//! detail behind these re-exports.

pub(crate) use crate::adapters::mcp::daemon::*;
