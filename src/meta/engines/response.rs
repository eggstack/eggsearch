use eggfetch_core::Response;

use super::error::EngineError;
use super::{marker_matches, read_bounded_body, ScrapeShape};

/// Recognize challenge markers before status errors; raw markers are checked only on failures to avoid matching normal page strings.
pub(crate) fn classify_search_failure(
    engine: &'static str,
    status: u16,
    body: &str,
    shape: &ScrapeShape,
    raw_markers: &[&'static str],
    retry_after_ms: Option<u64>,
) -> EngineError {
    let document = scraper::Html::parse_document(body);
    let mut rendered: Option<String> = None;
    for marker in shape.blocked_markers {
        match marker_matches(engine, *marker, &document, &mut rendered) {
            Ok(true) => {
                return EngineError::Blocked {
                    engine,
                    reason: format!(
                        "challenge page detected ({}) on HTTP {status}",
                        marker.label()
                    ),
                }
            }
            Ok(false) => continue,
            Err(error) => return error,
        }
    }
    for marker in raw_markers {
        if body.contains(marker) {
            return EngineError::Blocked {
                engine,
                reason: format!("challenge page detected ({marker}) on HTTP {status}"),
            };
        }
    }
    if status == 429 {
        return EngineError::RateLimited {
            engine,
            retry_after_ms,
        };
    }
    EngineError::BadStatus { engine, status }
}

/// Read non-success bodies too, so challenge responses can be classified before returning status errors.
pub(crate) async fn read_search_body(
    resp: Response,
    engine: &'static str,
    shape: &ScrapeShape,
    max_bytes: usize,
    raw_markers: &[&'static str],
) -> Result<String, EngineError> {
    let status = resp.status().as_u16();
    let retry_after_ms = super::retry_after_ms(&resp);
    let bytes = read_bounded_body(resp, engine, max_bytes).await?;
    let body = String::from_utf8_lossy(&bytes).into_owned();
    if (200..300).contains(&status) {
        Ok(body)
    } else {
        Err(classify_search_failure(
            engine,
            status,
            &body,
            shape,
            raw_markers,
            retry_after_ms,
        ))
    }
}
