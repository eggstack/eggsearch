//! eggsearch: a lightweight MCP (Model Context Protocol) metasearch
//! server for AI agents.
//!
//! This crate is application-first. The stable contract is the MCP tool
//! surface and the CLI. The narrow [`sdk`] module is an additional
//! application facade for supported native consumers; it does not make
//! the remaining Rust module tree a general semver-stable library.
//!
//! Intentionally reusable domain types live in [`core`] (request, response,
//! config, and identity types such as [`core::WebSearchRequest`]). The
//! remaining top-level modules (`fetch`, `integrations`, `mcp`, `meta`,
//! `platform`, `startup`, `update`) are internal implementation details
//! that remain `pub` only so the binary, integration tests, and fuzz
//! targets can link against them. They may change without a major version
//! bump. Downstream Rust consumers should use [`sdk`] for direct tool
//! execution, or depend only on `core` types and the MCP/CLI contract, not
//! on engines, adapters, tool internals, or deployment/update machinery.
//!
//! - [`challenge_replay`]: shared bounded challenge solve and replay for
//!   every fetch surface.
//! - [`core`]:    source card model, config, error, query types.
//! - [`meta`]:    metasearch adapter with vendored search engines.
//! - [`mcp`]:     MCP server (rmcp) exposing nine canonical tools:
//!   `build_evidence_bundle`, `fetch`, `knowledge_brief`, `provider_status`,
//!   `repo_map`, `repo_search`, `research_search`, `security_search`, and
//!   `web_search`. `web_fetch`, `batch_fetch`, and `repo_fetch` remain
//!   callable aliases.
//!
//! The `mock` feature exposes the test-only mock engine harness used by
//! the integration tests.
//!
//! The `browser` feature enables optional headless Chrome/Chromium
//! rendering for JavaScript-heavy pages via the Chrome DevTools Protocol.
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
