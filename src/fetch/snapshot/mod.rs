//! Deterministic change snapshots for fetched documents.

mod diff;
mod store;

use crate::core::config::FetchSnapshotSection;
use crate::core::fetch::{ExtractMode, FetchSnapshotRequest, WebFetchResponse};
use crate::fetch::cache::CacheScope;

pub(crate) use store::{
    compare_text, observe_removed, validate_request, SnapshotIdentity, SnapshotOutcome,
};

pub(crate) async fn removed_payload(
    config: FetchSnapshotSection,
    request: FetchSnapshotRequest,
    identity: SnapshotIdentity,
    url: &str,
    status: u16,
) -> serde_json::Value {
    let outcome = observe_removed(config, request, identity).await;
    let mut payload = serde_json::json!({
        "url": url,
        "final_url": url,
        "status": status,
        "fetched": false,
        "truncated": false,
        "trust": "external_untrusted",
        "text": null,
        "warnings": outcome.warnings,
        "structured_warnings": [],
        "cache_status": "miss"
    });
    if let Some(change) = outcome.change {
        payload["change"] = serde_json::to_value(change).unwrap_or(serde_json::Value::Null);
    }
    payload
}

pub(crate) async fn compare_response(
    config: FetchSnapshotSection,
    request: FetchSnapshotRequest,
    scope: CacheScope,
    url: String,
    extract_mode: ExtractMode,
    scoping_fingerprint: Option<u64>,
    response: &WebFetchResponse,
) -> SnapshotOutcome {
    if response.transport.as_deref() == Some("browser") {
        return SnapshotOutcome::warning("snapshot_browser_excluded");
    }
    let text = if let Some(document) = response.document.as_ref() {
        if document.document_truncated || document.block_truncated {
            return SnapshotOutcome::warning("snapshot_content_limit_exceeded");
        }
        let window_chars = response.raw_text_cap.unwrap_or(1_048_576);
        let projected = if !document.blocks.is_empty() {
            Some(crate::fetch::projection::project_document_text(
                &document.blocks,
                window_chars,
                document.text_format == "markdown",
            ))
        } else if !document.parts.is_empty() {
            Some(crate::fetch::projection::project_parts_text(
                &document.parts,
                window_chars,
            ))
        } else {
            None
        };
        match projected {
            Some((_, true)) => {
                return SnapshotOutcome::warning("snapshot_content_limit_exceeded");
            }
            Some((text, false)) => text,
            None => match response.text.as_deref() {
                Some(text) => text.to_string(),
                None => return SnapshotOutcome::warning("snapshot_content_unavailable"),
            },
        }
    } else if let Some(text) = response.text.as_deref() {
        text.to_string()
    } else {
        return SnapshotOutcome::warning("snapshot_content_unavailable");
    };
    let representation_class = match response.representation {
        Some(crate::core::fetch::FetchRepresentation::Html) => "html",
        Some(crate::core::fetch::FetchRepresentation::Markdown) => "markdown",
        Some(crate::core::fetch::FetchRepresentation::PdfText) => "pdf_text",
        Some(crate::core::fetch::FetchRepresentation::Document) => "document",
        None => "other",
    };
    let identity = SnapshotIdentity {
        scope,
        url,
        extract_mode,
        scoping_fingerprint,
        representation_class: representation_class.to_string(),
    };
    compare_text(config, request, identity, text).await
}
