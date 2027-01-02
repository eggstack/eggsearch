//! eggsearch is an application-first MCP metasearch server. Stable contracts are the MCP tool surface, CLI, and narrow [`sdk`] facade.
//! See `architecture/python-library.md` for the Rust consumer boundary.
//!
//! # Example
//!
//! Construct and validate a [`core::WebSearchRequest`] the same way the
//! MCP `web_search` tool does:
//!
//! ```
//! use eggsearch::core::WebSearchRequest;
//!
//! let mut req = WebSearchRequest::new("rust axum middleware");
//! req.max_results = Some(5);
//! req.providers = vec!["duckduckgo".to_string(), "brave".to_string()];
//! req.validate(512).expect("request is valid");
//! ```

//! The MCP server (rmcp) exposes nine canonical tools: `build_evidence_bundle`, `fetch`, `knowledge_brief`,
//! `provider_status`, `repo_map`, `repo_search`, `research_search`, `security_search`, and `web_search`. `web_fetch`,
//! `batch_fetch`, and `repo_fetch` remain callable aliases.

#![warn(missing_docs)]
#![deny(unsafe_code)]

pub mod challenge_replay;
pub mod core;
pub mod fetch;
pub mod integrations;
pub mod mcp;
pub mod meta;
pub mod platform;
pub(crate) mod process;
pub mod sdk;
pub mod serp_render;
pub mod startup;
pub mod update;

#[cfg(feature = "mock")]
#[doc(hidden)]
pub use meta::adapter::selection_test_harness as selection_test;
#[cfg(feature = "mock")]
#[doc(hidden)]
pub use meta::engines::test_harness as engine_parse_test;
#[cfg(feature = "mock")]
#[doc(hidden)]
pub use meta::local_inventory_cache::test_harness as bounded_command_test;
