//! MCP server adapter; its re-exported server types and tool contract are documented in `architecture/mcp.md`.

#![allow(missing_docs)]

pub mod advertisement;
pub mod excerpt_economy;
pub mod http;
pub mod output_schema;
pub mod plan_key;
pub mod policy;
pub mod progress;
pub mod projection;
pub mod server;
pub mod state;
pub mod tasks;
pub mod tool_contract;
pub mod tools;

pub use http::{McpPath, ServeOptions};
pub use policy::Policy;
pub use server::EggsearchServer;
pub use state::ServerState;

pub fn build_server(config: crate::core::config::AppConfig) -> anyhow::Result<EggsearchServer> {
    Ok(EggsearchServer::new(std::sync::Arc::new(
        ServerState::build(config)?,
    )))
}
