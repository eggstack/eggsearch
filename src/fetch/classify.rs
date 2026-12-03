#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchDisposition {
    UsefulContent,
    JavascriptShell,
    NonInteractiveVerification,
    InteractiveChallenge,
    RateLimited,
    AccessDenied,
    AuthenticationRequired,
    ServerError,
    Unsupported,
}

impl FetchDisposition {
    /// Whether the browser should wait for a scripted wall to clear.
    #[must_use]
    pub fn is_script_wall(&self) -> bool {
        matches!(
            self,
            Self::JavascriptShell | Self::NonInteractiveVerification
        )
    }
}

/// Code prefix the fetch path emits when a thin page looks script-mounted.
pub const RENDER_SUSPECTED_WARNING: &str = "render_suspected";

/// Rendered text below this length never overrides an interstitial status.
const RENDERED_CONTENT_MIN_CHARS: usize = 200;

/// Longest page that may be classified by an explicit gate instruction.
const JAVASCRIPT_GATE_MAX_CHARS: usize = 200;

/// Instructions a short page uses when it needs scripting to render.
const JAVASCRIPT_GATE_MARKERS: [&str; 4] = [
    "enable javascript",
    "javascript is required",
    "requires javascript",
    "use a headless browser",
];

pub fn classify_response(
    status: u16,
    content_type: Option<&str>,
    title: Option<&str>,
    text_len: usize,
    body_snippet: &[u8],
) -> FetchDisposition {
    classify_response_with_text(status, content_type, title, text_len, body_snippet, "")
}

/// Classify a response whose readable extraction is known.
///
/// The extraction decides challenge identity together with the markup, so a
/// document that embeds a widget is not classified as a wall. An empty
/// extraction means the caller only has a bounded body prefix.
pub fn classify_response_with_text(
    status: u16,
    content_type: Option<&str>,
    title: Option<&str>,
    text_len: usize,
    body_snippet: &[u8],
    text: &str,
) -> FetchDisposition {
    if status == 401 {
        return FetchDisposition::AuthenticationRequired;
    }

    let ct = content_type.unwrap_or("");
    let is_html = ct.is_empty() || ct.contains("text/html");
    if is_html {
        let title_lower = title.unwrap_or("").to_lowercase();
        let body_text = String::from_utf8_lossy(body_snippet);
        let body_lower = body_text.to_lowercase();

        match crate::fetch::challenge::detect(title, &body_text, text) {
            Some(crate::fetch::challenge::ChallengeKind::Interactive) => {
                return FetchDisposition::InteractiveChallenge
            }
            Some(crate::fetch::challenge::ChallengeKind::Verification) => {
                return FetchDisposition::NonInteractiveVerification
            }
            Some(
                crate::fetch::challenge::ChallengeKind::Anubis
                | crate::fetch::challenge::ChallengeKind::Altcha,
            )
            | None => {}
        }
        if is_javascript_shell(&title_lower, text_len, &body_lower) {
            return FetchDisposition::JavascriptShell;
        }
        // After rendering, accept substantial content only for 202/429; other failures remain failures.
        if matches!(status, 202 | 429) && text_len >= RENDERED_CONTENT_MIN_CHARS {
            return FetchDisposition::UsefulContent;
        }
    }

    match status {
        403 | 404 => FetchDisposition::AccessDenied,
        429 => FetchDisposition::RateLimited,
        500..=599 => FetchDisposition::ServerError,
        _ => FetchDisposition::UsefulContent,
    }
}

/// Accept rendered content only on success/redirect or after a recognized wall completes.
#[must_use]
pub fn rendered_result_serves(status: Option<u16>, challenge_completed: bool) -> bool {
    challenge_completed || status.is_some_and(|status| (200..400).contains(&status))
}

/// The readable text below which a document may be script-mounted.
pub const SCRIPT_GATED_TEXT_FLOOR: usize = 200;

/// Raw body bytes per readable character below which the text is proportionate
/// to the markup that carries it.
pub const SCRIPT_MOUNTED_BYTES_PER_TEXT_CHAR: usize = 32;

/// Whether a document's readable text arrives only after scripting runs.
///
/// A script-mounted page ships its content in scripts, so its readable text is
/// thin while the body that carries it is not. The predicate uses the extracted
/// text length it is given and the supplied body's own length, and computes the
/// case-insensitive `<script` marker count from that body rather than reading a
/// render-path count. Counting markers allocates one ASCII-lowercased copy of
/// the body per call. The pre-M069 predicate also lowercased the same body with
/// `to_lowercase()` and made a second `<` scan, so this is not new work relative
/// to what it replaced. A body with fewer than two script tags carries no
/// mounted content, and a body that yields
/// `SCRIPT_MOUNTED_BYTES_PER_TEXT_CHAR` bytes or more per readable character is
/// treated as script-mounted.
#[must_use]
pub fn content_arrives_after_scripting(body: &str, text_len: usize) -> bool {
    if text_len >= SCRIPT_GATED_TEXT_FLOOR {
        return false;
    }
    let script_count = body.to_ascii_lowercase().matches("<script").count();
    if script_count < 2 {
        return false;
    }
    body.len() >= SCRIPT_MOUNTED_BYTES_PER_TEXT_CHAR.saturating_mul(text_len.max(1))
}

fn is_javascript_shell(_title_lower: &str, text_len: usize, body: &str) -> bool {
    let body_lower = body.to_lowercase();

    if text_len < JAVASCRIPT_GATE_MAX_CHARS
        && JAVASCRIPT_GATE_MARKERS
            .iter()
            .any(|marker| body_lower.contains(marker))
    {
        return true;
    }

    if text_len < 50
        && (body_lower.contains("<div id=\"root\"")
            || body_lower.contains("<div id=\"app\"")
            || body_lower.contains("<div id=\"__next\""))
    {
        return true;
    }

    let script_count = body_lower.matches("<script").count();
    let tag_count = body_lower.matches('<').count();

    if tag_count > 0 {
        let ratio = script_count as f64 / tag_count as f64;
        if ratio > 0.3 && text_len < 100 && body_lower.contains("<body") {
            return true;
        }
    }

    if text_len < 50 && script_count >= 3 && body_lower.contains("<body") {
        return true;
    }

    false
}

pub fn browser_rendering_is_warranted(
    status: u16,
    content_type: Option<&str>,
    title: Option<&str>,
    text: &str,
    body: &[u8],
) -> bool {
    let body_text = String::from_utf8_lossy(body);
    let text_len = crate::fetch::challenge::readable_chars(text);
    crate::fetch::challenge::detect(title, &body_text, text).is_some()
        || classify_response_with_text(status, content_type, title, text_len, body, text)
            .is_script_wall()
}

/// Response that carried a gate or a shell instead of the requested document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterstitialKind {
    /// A consent or continuation gate the origin serves before the document.
    ConsentGate,
    /// A page whose body yielded no readable text.
    EmptyShell,
}

impl InterstitialKind {
    /// Stable kind name used in warnings.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConsentGate => "consent gate",
            Self::EmptyShell => "empty shell",
        }
    }
}

/// Readable text below which a short page may be a gate rather than a document.
const CONSENT_GATE_MAX_TEXT_CHARS: usize = 400;

/// Instructions a consent or continuation gate shows instead of the document.
const CONSENT_GATE_MARKERS: [&str; 5] = [
    "click the button below to continue",
    "click below to continue",
    "before you continue",
    "consent to continue",
    "agree to continue",
];

/// Classify a successful HTML response that returned a gate or a shell.
///
/// The extraction is what the caller would read. A response that yields no
/// readable text at all is an empty shell; a short response that carries a
/// continuation instruction is a consent gate; anything longer is a document.
#[must_use]
pub fn classify_interstitial(status: u16, is_html: bool, text: &str) -> Option<InterstitialKind> {
    if !is_html || !(200..300).contains(&status) {
        return None;
    }
    let readable = crate::fetch::challenge::readable_chars(text);
    if readable == 0 {
        return Some(InterstitialKind::EmptyShell);
    }
    if readable >= CONSENT_GATE_MAX_TEXT_CHARS {
        return None;
    }
    let lowered = text.to_lowercase();
    CONSENT_GATE_MARKERS
        .iter()
        .any(|marker| lowered.contains(marker))
        .then_some(InterstitialKind::ConsentGate)
}

/// Structured warning naming an interstitial response.
#[must_use]
pub fn interstitial_warning(kind: InterstitialKind) -> crate::core::warning::AgentWarning {
    let message = match kind {
        InterstitialKind::ConsentGate => {
            "interstitial page detected (consent gate): the response is a consent gate, not the requested document"
        }
        InterstitialKind::EmptyShell => {
            "interstitial page detected (empty shell): the response carried no readable document text"
        }
    };
    crate::core::warning::AgentWarning::new(
        crate::core::warning::WarningCode::FetchInterstitialPage,
        message.to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_mounted_shape_fires_and_a_complete_page_of_comparable_size_does_not() {
        // Read at run time rather than with `include_str!` so a test fixture never
        // has to be listed in `[package] include` and shipped to users.
        let fixture = |name: &str| {
            std::fs::read_to_string(format!(
                "{}/tests/fixtures/m069/{name}",
                env!("CARGO_MANIFEST_DIR")
            ))
            .expect("retained M069 fixture")
        };
        let mounted = fixture("script-mounted.html");
        let complete = fixture("complete-article.html");
        assert_eq!(mounted.matches("<script").count(), 2);
        assert!(complete.len() >= mounted.len() / 2);
        assert!(
            content_arrives_after_scripting(&mounted, 23),
            "the retained shape must be treated as script-mounted"
        );
        assert!(
            !content_arrives_after_scripting(&complete, 5_400),
            "a complete page of comparable size must not be"
        );
        assert!(!content_arrives_after_scripting(
            &mounted,
            SCRIPT_GATED_TEXT_FLOOR
        ));
        assert!(!content_arrives_after_scripting(
            "<html><body>thin</body></html>",
            4
        ));
    }

    #[test]
    fn browser_warrant_classification_is_feature_independent() {
        assert!(browser_rendering_is_warranted(
            200,
            Some("text/html"),
            Some("Checking your browser"),
            "",
            b"<html><body>Please wait</body></html>",
        ));
        assert!(browser_rendering_is_warranted(
            200,
            Some("text/html"),
            Some("App"),
            "",
            br#"<html><body><div id="root"></div><script src="a.js"></script><script src="b.js"></script><script src="c.js"></script></body></html>"#,
        ));
        let article = "Ordinary readable article content. ".repeat(10);
        assert!(!browser_rendering_is_warranted(
            200,
            Some("text/html"),
            Some("Article"),
            &article,
            b"<html><body>Ordinary readable article content.</body></html>",
        ));
        assert!(
            !browser_rendering_is_warranted(
                200,
                Some("text/html"),
                Some("Article"),
                &article,
                b"<html><body>verifying<script src=\"a.js\"></script></body></html>",
            ),
            "a complete extraction is not escalated because its markup says verifying"
        );
    }

    #[test]
    fn a_successful_gate_or_shell_is_not_a_document() {
        let consent = "Amazon.com Click the button below to continue shopping Continue shopping Conditions of Use Privacy Policy";
        assert_eq!(
            classify_interstitial(200, true, consent),
            Some(InterstitialKind::ConsentGate)
        );
        assert_eq!(
            classify_interstitial(200, true, "\n\n"),
            Some(InterstitialKind::EmptyShell)
        );
        assert_eq!(
            classify_interstitial(200, true, ""),
            Some(InterstitialKind::EmptyShell)
        );
        assert_eq!(classify_interstitial(403, true, ""), None);
        assert_eq!(classify_interstitial(200, false, ""), None);
        let article = format!(
            "{}Before you continue, we use cookies.",
            "Read more about our work. ".repeat(30)
        );
        assert_eq!(
            classify_interstitial(200, true, &article),
            None,
            "a document stays a document whatever its footer says"
        );
    }

    #[test]
    fn an_interstitial_warning_names_its_kind() {
        let consent = interstitial_warning(InterstitialKind::ConsentGate);
        assert_eq!(
            consent.code,
            crate::core::warning::WarningCode::FetchInterstitialPage
        );
        assert_eq!(consent.code.as_str(), "fetch_interstitial_page");
        assert!(
            consent.message.contains("consent gate"),
            "{}",
            consent.message
        );
        assert!(interstitial_warning(InterstitialKind::EmptyShell)
            .message
            .contains("empty shell"));
        assert_eq!(InterstitialKind::ConsentGate.as_str(), "consent gate");
        assert_eq!(InterstitialKind::EmptyShell.as_str(), "empty shell");
    }

    #[test]
    fn only_the_two_script_wall_dispositions_wait_for_completion() {
        assert!(FetchDisposition::JavascriptShell.is_script_wall());
        assert!(FetchDisposition::NonInteractiveVerification.is_script_wall());
        for settled in [
            FetchDisposition::UsefulContent,
            FetchDisposition::InteractiveChallenge,
            FetchDisposition::RateLimited,
            FetchDisposition::AccessDenied,
            FetchDisposition::AuthenticationRequired,
            FetchDisposition::ServerError,
            FetchDisposition::Unsupported,
        ] {
            assert!(!settled.is_script_wall(), "{settled:?} must not wait");
        }
    }

    #[test]
    fn a_render_serves_only_when_it_improved_on_the_status() {
        assert!(rendered_result_serves(Some(200), false));
        assert!(rendered_result_serves(Some(302), false));
        assert!(
            rendered_result_serves(Some(503), true),
            "a completed wall is served whatever the document status says"
        );
        assert!(
            !rendered_result_serves(Some(500), false),
            "an error page the browser only re-rendered is not the document"
        );
        assert!(!rendered_result_serves(None, false));
        assert!(
            rendered_result_serves(None, true),
            "a completed wall is served even without an observed status"
        );
    }

    #[test]
    fn useful_content() {
        assert_eq!(
            classify_response(
                200,
                Some("text/html"),
                Some("My Page"),
                500,
                b"<html><body>Hello world</body></html>"
            ),
            FetchDisposition::UsefulContent
        );
    }

    #[test]
    fn http_401_returns_auth_required() {
        assert_eq!(
            classify_response(401, Some("text/html"), None, 0, b""),
            FetchDisposition::AuthenticationRequired
        );
    }

    #[test]
    fn http_403_returns_access_denied() {
        assert_eq!(
            classify_response(403, Some("text/html"), None, 0, b""),
            FetchDisposition::AccessDenied
        );
    }

    #[test]
    fn http_429_returns_rate_limited() {
        assert_eq!(
            classify_response(429, Some("text/html"), None, 0, b""),
            FetchDisposition::RateLimited
        );
    }

    #[test]
    fn http_500_returns_server_error() {
        assert_eq!(
            classify_response(500, Some("text/html"), None, 0, b""),
            FetchDisposition::ServerError
        );
    }

    #[test]
    fn interstitial_status_with_a_rendered_page_is_useful_content() {
        assert_eq!(
            classify_response(
                429,
                Some("text/html"),
                Some("rust programming language - Brave Search"),
                12000,
                b"<html><body><div data-type=\"web\">results</div></body></html>"
            ),
            FetchDisposition::UsefulContent
        );
    }

    #[test]
    fn a_short_interstitial_document_keeps_its_status() {
        assert_eq!(
            classify_response(
                429,
                Some("text/html"),
                Some("Brave Search"),
                26,
                b"<html></html>"
            ),
            FetchDisposition::RateLimited
        );
        assert_eq!(
            classify_response(
                500,
                Some("text/html"),
                Some("Server"),
                900,
                b"<html></html>"
            ),
            FetchDisposition::ServerError
        );
        assert_eq!(
            classify_response(
                403,
                Some("text/html"),
                Some("Denied"),
                900,
                b"<html></html>"
            ),
            FetchDisposition::AccessDenied
        );
    }

    #[test]
    fn scripted_wall_beats_its_status() {
        let body = b"<html><body>Verifying you're not a bot. Quick check before you continue searching.</body></html>";
        assert_eq!(
            classify_response(429, Some("text/html"), Some("Brave Search"), 64, body),
            FetchDisposition::NonInteractiveVerification
        );
    }

    #[test]
    fn offering_a_traditional_captcha_is_not_an_interactive_challenge() {
        let body = b"<html><body><button>Verify</button><a>Switch to traditional CAPTCHA</a></body></html>";
        assert_eq!(
            classify_response(429, Some("text/html"), Some("Brave Search"), 500, body),
            FetchDisposition::UsefulContent
        );
    }

    #[test]
    fn non_html_returns_useful() {
        assert_eq!(
            classify_response(200, Some("application/json"), None, 0, b"{}"),
            FetchDisposition::UsefulContent
        );
    }

    #[test]
    fn interactive_challenge_detected() {
        assert_eq!(
            classify_response(
                200,
                Some("text/html"),
                Some("Access Denied"),
                200,
                b"<html><body>Access Denied</body></html>"
            ),
            FetchDisposition::InteractiveChallenge
        );
    }

    #[test]
    fn captcha_body_marker() {
        assert_eq!(
            classify_response(
                200,
                Some("text/html"),
                Some("Just a moment"),
                300,
                b"<html><body><div class='cf-turnstile'></div></body></html>"
            ),
            FetchDisposition::InteractiveChallenge
        );
    }

    #[test]
    fn noninteractive_verification_detected() {
        assert_eq!(
            classify_response(
                200,
                Some("text/html"),
                Some("Just a moment..."),
                200,
                b"<html><body>Please wait while we verify your browser</body></html>"
            ),
            FetchDisposition::NonInteractiveVerification
        );
    }

    #[test]
    fn js_shell_empty_root() {
        let body = r#"<html><head><title>App</title></head><body><div id="root"></div><script src="app.js"></script><script src="chunk.js"></script><script src="vendor.js"></script></body></html>"#;
        assert_eq!(
            classify_response(200, Some("text/html"), Some("App"), 20, body.as_bytes()),
            FetchDisposition::JavascriptShell
        );
    }

    #[test]
    fn js_shell_high_script_density() {
        let body = r#"<html><body><script></script><script></script><script></script><div></div></body></html>"#;
        assert_eq!(
            classify_response(200, Some("text/html"), Some("App"), 10, body.as_bytes()),
            FetchDisposition::JavascriptShell
        );
    }

    #[test]
    fn a_short_gate_instruction_is_a_javascript_shell() {
        let body = br#"<html><head><title>JavaScript required</title></head><body><p>Either use a headless browser or enable JavaScript to continue.</p></body></html>"#;
        assert_eq!(
            classify_response(
                200,
                Some("text/html"),
                Some("JavaScript required"),
                66,
                body
            ),
            FetchDisposition::JavascriptShell
        );
    }

    #[test]
    fn a_long_page_that_mentions_javascript_stays_useful() {
        let text = "This guide explains how JavaScript runs in the browser. ".repeat(8);
        let body = format!("<html><body><p>{text}</p></body></html>");
        assert_eq!(
            classify_response(
                200,
                Some("text/html"),
                Some("Guide"),
                text.chars().count(),
                body.as_bytes()
            ),
            FetchDisposition::UsefulContent
        );
    }

    #[test]
    fn an_interactive_challenge_keeps_precedence_over_a_gate_instruction() {
        let body = br#"<html><body><div class="cf-turnstile"></div><p>Enable JavaScript to continue.</p></body></html>"#;
        assert_eq!(
            classify_response(200, Some("text/html"), None, 32, body),
            FetchDisposition::InteractiveChallenge
        );
    }

    #[derive(Debug)]
    struct SharedFixture {
        status: u16,
        content_type: &'static str,
        title: Option<&'static str>,
        body: &'static str,
        text_len: usize,
    }

    const SHARED_FIXTURES: &[SharedFixture] = &[
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: None,
            body: r#"<script id="anubis_challenge" type="application/json">{}</script>"#,
            text_len: 0,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: None,
            body: "Anubis could not load its JavaScript. The server may be overloaded.",
            text_len: 70,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: None,
            body: r#"<div class="captcha-wrap">challenge</div>"#,
            text_len: 9,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: None,
            body: "JavaScript is required to complete this challenge",
            text_len: 48,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: None,
            body: r#"<div class="cf-turnstile"></div>"#,
            text_len: 32,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("Just a moment..."),
            body: "<html><body></body></html>",
            text_len: 0,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("Rust Programming Language"),
            body: "<html><body>Rust is fast.</body></html>",
            text_len: 21,
        },
        SharedFixture {
            status: 200,
            content_type: "text/markdown",
            title: None,
            body: "# Heading\n\nOrdinary markdown body.",
            text_len: 31,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: None,
            body: "Please wait while the page loads.",
            text_len: 27,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("Loading"),
            body: "<html><body>Loading...</body></html>",
            text_len: 10,
        },
        SharedFixture {
            status: 200,
            content_type: "application/json",
            title: None,
            body: "anubis_challenge",
            text_len: 15,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("Checking your browser"),
            body: "<html><body>Please wait</body></html>",
            text_len: 10,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("App"),
            body: r#"<html><body><div id="root"></div><script src="a.js"></script><script src="b.js"></script><script src="c.js"></script></body></html>"#,
            text_len: 10,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("Article"),
            body: "<html><body>Ordinary readable article content.</body></html>",
            text_len: 500,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("My Page"),
            body: "<html><body>Hello world</body></html>",
            text_len: 500,
        },
        SharedFixture {
            status: 401,
            content_type: "text/html",
            title: None,
            body: "",
            text_len: 0,
        },
        SharedFixture {
            status: 403,
            content_type: "text/html",
            title: None,
            body: "",
            text_len: 0,
        },
        SharedFixture {
            status: 429,
            content_type: "text/html",
            title: None,
            body: "",
            text_len: 0,
        },
        SharedFixture {
            status: 500,
            content_type: "text/html",
            title: None,
            body: "",
            text_len: 0,
        },
        SharedFixture {
            status: 429,
            content_type: "text/html",
            title: Some("rust programming language - Brave Search"),
            body: "<html><body><div data-type=\"web\">results</div></body></html>",
            text_len: 12000,
        },
        SharedFixture {
            status: 429,
            content_type: "text/html",
            title: Some("Brave Search"),
            body: "<html></html>",
            text_len: 26,
        },
        SharedFixture {
            status: 500,
            content_type: "text/html",
            title: Some("Server"),
            body: "<html></html>",
            text_len: 900,
        },
        SharedFixture {
            status: 403,
            content_type: "text/html",
            title: Some("Denied"),
            body: "<html></html>",
            text_len: 900,
        },
        SharedFixture {
            status: 429,
            content_type: "text/html",
            title: Some("Brave Search"),
            body: "<html><body>Verifying you're not a bot. Quick check before you continue searching.</body></html>",
            text_len: 64,
        },
        SharedFixture {
            status: 429,
            content_type: "text/html",
            title: Some("Brave Search"),
            body: "<html><body><button>Verify</button><a>Switch to traditional CAPTCHA</a></body></html>",
            text_len: 500,
        },
        SharedFixture {
            status: 200,
            content_type: "application/json",
            title: None,
            body: "{}",
            text_len: 0,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("Access Denied"),
            body: "<html><body>Access Denied</body></html>",
            text_len: 200,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("Just a moment"),
            body: "<html><body><div class='cf-turnstile'></div></body></html>",
            text_len: 300,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("Just a moment..."),
            body: "<html><body>Please wait while we verify your browser</body></html>",
            text_len: 200,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("App"),
            body: r#"<html><head><title>App</title></head><body><div id="root"></div><script src="app.js"></script><script src="chunk.js"></script><script src="vendor.js"></script></body></html>"#,
            text_len: 20,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("App"),
            body: "<html><body><script></script><script></script><script></script><div></div></body></html>",
            text_len: 10,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("JavaScript required"),
            body: "<html><head><title>JavaScript required</title></head><body><p>Either use a headless browser or enable JavaScript to continue.</p></body></html>",
            text_len: 66,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("Guide"),
            body: "<html><body><p>This guide explains how JavaScript runs in the browser. This guide explains how JavaScript runs in the browser. This guide explains how JavaScript runs in the browser. This guide explains how JavaScript runs in the browser. This guide explains how JavaScript runs in the browser. This guide explains how JavaScript runs in the browser. This guide explains how JavaScript runs in the browser. This guide explains how JavaScript runs in the browser.</p></body></html>",
            text_len: 464,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: None,
            body: r#"<html><body><div class="cf-turnstile"></div><p>Enable JavaScript to continue.</p></body></html>"#,
            text_len: 32,
        },
        SharedFixture {
            status: 200,
            content_type: "text/html",
            title: Some("Article"),
            body: "<html><head><script src=\"a.js\"></script></head><body><p>This is a real page with lots of text content that makes it useful.</p></body></html>",
            text_len: 500,
        },
    ];

    #[test]
    fn the_two_classifiers_agree_on_every_shared_fixture() {
        use crate::fetch::challenge::ChallengeKind;
        for fixture in SHARED_FIXTURES {
            let is_html = fixture.content_type.contains("text/html");
            let text = "x".repeat(fixture.text_len);
            let detected = crate::fetch::challenge::detect_html(
                is_html,
                fixture.title,
                fixture.body.as_bytes(),
                &text,
            );
            let disposition = classify_response_with_text(
                fixture.status,
                Some(fixture.content_type),
                fixture.title,
                fixture.text_len,
                fixture.body.as_bytes(),
                &text,
            );
            assert_eq!(
                detected == Some(ChallengeKind::Interactive),
                disposition == FetchDisposition::InteractiveChallenge,
                "the classifiers must agree on interactivity for {fixture:?}"
            );
            assert_eq!(
                detected == Some(ChallengeKind::Verification),
                disposition == FetchDisposition::NonInteractiveVerification,
                "the classifiers must agree on script-completion for {fixture:?}"
            );
        }
    }

    #[test]
    fn a_script_completed_shell_is_not_an_interactive_challenge() {
        assert_eq!(
            classify_response(
                403,
                Some("text/html"),
                Some("Just a moment..."),
                32,
                b"<html><body><div id=\"cf-chl\"></div></body></html>"
            ),
            FetchDisposition::NonInteractiveVerification
        );
        assert_eq!(
            classify_response(
                403,
                Some("text/html"),
                None,
                32,
                b"<html><body><div id=\"cf-chl\"></div><div class=\"cf-turnstile\"></div></body></html>"
            ),
            FetchDisposition::InteractiveChallenge
        );
    }

    #[test]
    fn useful_content_with_scripts_and_text() {
        let body = r#"<html><head><script src="a.js"></script></head><body><p>This is a real page with lots of text content that makes it useful.</p></body></html>"#;
        assert_eq!(
            classify_response(
                200,
                Some("text/html"),
                Some("Article"),
                500,
                body.as_bytes()
            ),
            FetchDisposition::UsefulContent
        );
    }
}
