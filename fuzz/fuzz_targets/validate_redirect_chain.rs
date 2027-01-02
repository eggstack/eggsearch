#![no_main]

use libfuzzer_sys::fuzz_target;
use eggsearch::fetch::limits::{validate_url, FetchLimits};

// Fuzzes synchronous redirect shape checks; DNS resolution is covered by `src/fetch/limits.rs` tests.
fuzz_target!(|data: &str| {
    let limits = FetchLimits::default();

    let mut hops: Vec<String> = Vec::new();
    let mut last_result = None;
    for line in data.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let result = validate_url(line, &limits);
        if result.is_err() {
            break;
        }
        let url = result.expect("checked above");
        assert!(
            matches!(url.scheme(), "http" | "https"),
            "accepted hop must be http(s), got {:?}",
            url.scheme()
        );
        assert!(
            url.username().is_empty() && url.password().is_none(),
            "accepted hop must not carry credentials"
        );
        hops.push(url.to_string());
        last_result = Some(url);
    }

    let non_empty_lines = data.lines().filter(|l| !l.trim().is_empty()).count();
    assert!(hops.len() <= non_empty_lines);
    assert_eq!(last_result.is_some(), !hops.is_empty());
});