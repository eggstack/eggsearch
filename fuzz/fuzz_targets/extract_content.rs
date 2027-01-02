#![no_main]

use libfuzzer_sys::fuzz_target;
use eggsearch::core::sanitize::SNIPPET_MAX_CHARS;
use eggsearch::fetch::extract::extract_content;

fuzz_target!(|data: &[u8]| {
    let (title, desc, text, links, warnings, truncated, links_seen, links_truncated) =
        extract_content(data, "https://example.com/", 5000, true);
    if let Some(ref t) = title {
        assert!(t.chars().all(|c| !c.is_control() || c == '\n'));
        assert!(t.chars().count() <= SNIPPET_MAX_CHARS);
    }
    // Whitespace-only content is a valid empty description.
    if let Some(ref d) = desc {
        assert!(d.chars().count() <= SNIPPET_MAX_CHARS);
    }
    assert!(links.len() <= 100);
    if !truncated {
        assert!(text.chars().count() <= 5000);
    }
    let _ = warnings;
    let _ = links_seen;
    let _ = links_truncated;
});
