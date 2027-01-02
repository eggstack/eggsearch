use super::super::{collect_cache_headers, AcceptPolicy, FetchClient, FetchError, FetchLimits};
use super::{test_client, test_limits};
use httpmock::prelude::*;
use std::time::Duration;

#[test]
fn collect_cache_headers_joins_repeated_list_headers() {
    let mut headers = http::HeaderMap::new();
    headers.append("cache-control", "max-age=60".parse().unwrap());
    headers.append("cache-control", "no-store".parse().unwrap());
    headers.append("vary", "Accept-Encoding".parse().unwrap());
    headers.append("vary", "Accept-Language".parse().unwrap());
    headers.insert("etag", "\"abc\"".parse().unwrap());
    headers.insert("x-ignored", "yes".parse().unwrap());

    let collected = collect_cache_headers(&headers);

    assert_eq!(
        collected.get("cache-control").map(String::as_str),
        Some("max-age=60, no-store")
    );
    assert_eq!(
        collected.get("vary").map(String::as_str),
        Some("Accept-Encoding, Accept-Language")
    );
    assert_eq!(collected.get("etag").map(String::as_str), Some("\"abc\""));
    assert!(!collected.contains_key("x-ignored"));
}

#[tokio::test]
async fn fetch_conditional_uses_pdf_body_cap() {
    let server = MockServer::start();
    let body = vec![b'p'; 4_000];
    let mock = server.mock(|when, then| {
        when.method(GET).path("/paper.pdf");
        then.status(200)
            .header("content-type", "application/pdf")
            .body(body.clone());
    });
    let limits = FetchLimits {
        max_bytes: 1_000,
        pdf_enabled: true,
        ..test_limits()
    };
    let client =
        FetchClient::new(limits, "eggsearch/test".to_string(), true).expect("client builds");

    let (status, _, bytes, truncated) = client
        .fetch_conditional(&server.url("/paper.pdf"), &[], AcceptPolicy::Markdown, None)
        .await
        .expect("conditional fetch respects the PDF cap");

    assert_eq!(status, 200);
    assert_eq!(bytes.len(), 4_000);
    assert!(!truncated);
    mock.assert();
}

#[tokio::test]
async fn fetch_conditional_waits_for_the_origin_permit() {
    use crate::fetch::origin::{OriginController, OriginKey, OriginPolicy};

    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/permit");
        then.status(200)
            .header("content-type", "text/plain")
            .body("ok");
    });
    let url = server.url("/permit");
    let key = OriginKey::from_url(&url::Url::parse(&url).expect("url")).expect("origin key");
    let controller = OriginController::new(
        OriginPolicy {
            http_concurrency: 1,
            ..OriginPolicy::default()
        },
        8,
    );
    let held = controller.acquire(&key).await.expect("permit acquired");
    let client = test_client();
    let mut handle = tokio::spawn(async move {
        client
            .fetch_conditional(&url, &[], AcceptPolicy::Markdown, Some(&controller))
            .await
    });

    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(
        !handle.is_finished(),
        "conditional fetch must wait for the origin permit"
    );

    drop(held);
    let result = tokio::time::timeout(Duration::from_secs(5), &mut handle)
        .await
        .expect("conditional fetch finishes once the permit is released")
        .expect("task joins")
        .expect("conditional fetch succeeds");
    assert_eq!(result.0, 200);
    mock.assert();
}

#[tokio::test]
async fn fetch_conditional_records_failure_and_opens_the_circuit() {
    use crate::fetch::origin::{OriginController, OriginKey, OriginPolicy};

    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/unavailable");
        then.status(503).body("unavailable");
    });
    let url = server.url("/unavailable");
    let key = OriginKey::from_url(&url::Url::parse(&url).expect("url")).expect("origin key");
    let controller = OriginController::new(
        OriginPolicy {
            circuit_failure_threshold: 1,
            ..OriginPolicy::default()
        },
        8,
    );
    let client = test_client();

    let (status, _, _, _) = client
        .fetch_conditional(&url, &[], AcceptPolicy::Markdown, Some(&controller))
        .await
        .expect("503 response is returned");
    assert_eq!(status, 503);
    assert!(
        controller.circuit_is_open(&key).await.is_some(),
        "retryable status must open the circuit"
    );
    mock.assert_calls(1);

    let error = client
        .fetch_conditional(&url, &[], AcceptPolicy::Markdown, Some(&controller))
        .await
        .expect_err("open circuit must block the next conditional fetch");
    match error {
        FetchError::NetworkError(message) => {
            assert!(message.contains("origin backoff"), "got: {message}");
        }
        other => panic!("expected network error, got {other:?}"),
    }
    mock.assert_calls(1);
}
