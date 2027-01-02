#![allow(missing_docs)]

mod bounded;
pub mod claude;
pub mod codegg;
pub mod codex;
mod common;
pub mod cursor;
mod entries;
mod execute;
mod http_verification;
mod json_store;
mod native;
pub mod opencode;
mod paths;
mod plan;
mod readback;
mod registry;
pub mod vscode;
pub mod zed;

pub use common::{
    render, run, summaries, IntegrationReport, IntegrationSummary, RenderedForTest, HTTP_ENDPOINT,
};
pub use registry::{find_adapter, valid_harness_list, ReadbackState, Scope, Strategy, Transport};
