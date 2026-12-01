//! Anti-bot challenge detection for plain HTTP fetches.

/// Anti-bot challenge family a fetched page appears to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChallengeKind {
    /// Anubis proof-of-work wall.
    Anubis,
    /// ALTCHA proof-of-work wall.
    Altcha,
    /// Interactive CAPTCHA or human-verification wall.
    Interactive,
    /// Non-interactive browser verification interstitial.
    Verification,
}

impl ChallengeKind {
    /// Stable lowercase family name used in warnings.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Anubis => "anubis",
            Self::Altcha => "altcha",
            Self::Interactive => "interactive",
            Self::Verification => "verification",
        }
    }
}

/// Family names a classified refusal detail may carry.
const CHALLENGE_KIND_NAMES: [&str; 4] = ["anubis", "altcha", "interactive", "verification"];

/// Titles that name an interactive challenge.
const INTERACTIVE_TITLE_MARKERS: [&str; 3] =
    ["access denied", "security check", "verify you are human"];

/// Body markers that name an interactive CAPTCHA widget.
const INTERACTIVE_WIDGET_MARKERS: [&str; 5] = [
    "cf-turnstile",
    "g-recaptcha",
    "h-captcha",
    "hcaptcha.com",
    "recaptcha/api",
];

/// Body markers that name an interactive wall in prose.
const INTERACTIVE_TEXT_MARKERS: [&str; 2] = ["verify you are human", "interactive challenge"];

/// Title and body markers that name a script-completed verification wall.
const VERIFICATION_MARKERS: [&str; 4] = [
    "just a moment",
    "checking your browser",
    "verifying",
    "security verification",
];

/// Body markers that name a script-completed interstitial shell carrying no widget.
const SCRIPT_COMPLETED_BODY_MARKERS: [&str; 2] = ["challenge-platform", "cf-chl"];

/// Body markers that name a network refusal no browser can clear.
const NETWORK_BLOCK_MARKERS: [&str; 1] = ["your network appears to be sending automated queries"];

/// Response headers that name a script-completed wall regardless of the body.
const CHALLENGE_HEADER_SIGNALS: [&str; 2] = ["x-amzn-waf-action", "cf-mitigated"];

/// Prefix of a classified challenge detail.
const CHALLENGE_DETAIL_PREFIX: &str = "challenge page detected (";

/// Prefix of a classified network-block detail.
const BLOCK_DETAIL_PREFIX: &str = "blocked by ";

/// Longest body prefix read to classify a refused response.
pub const WALL_SNIFF_BYTES: usize = 8192;

/// A refused response classified from a bounded body prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalWall {
    /// A challenge wall a browser may clear.
    Challenge(ChallengeKind),
    /// A network refusal no browser can clear, named by the matched marker.
    Block(&'static str),
}

/// Detect a challenge page from its title and body.
#[must_use]
pub fn detect(title: Option<&str>, body: &str) -> Option<ChallengeKind> {
    detect_lowered(&title.unwrap_or("").to_lowercase(), &body.to_lowercase())
}

/// Detect a challenge only for an HTML representation.
#[must_use]
pub fn detect_html(is_html: bool, title: Option<&str>, body: &[u8]) -> Option<ChallengeKind> {
    if !is_html {
        return None;
    }
    detect(title, &String::from_utf8_lossy(body))
}

/// Structured warning naming a detected challenge family, if any.
#[must_use]
pub fn warnings(challenge: Option<ChallengeKind>) -> Vec<crate::core::warning::AgentWarning> {
    challenge
        .map(|kind| {
            vec![crate::core::warning::AgentWarning::new(
                crate::core::warning::WarningCode::FetchChallengePage,
                format!(
                    "challenge page detected ({}): the response is an anti-bot challenge, not the requested document",
                    kind.as_str()
                ),
            )]
        })
        .unwrap_or_default()
}

/// Whether browser rendering should retry an automated-client status.
/// Search and fetch share `429`/`5xx`; auth, denial, and not-found do not escalate.
#[must_use]
pub const fn is_browser_gated_status(status: u16) -> bool {
    matches!(status, 429 | 500..=599)
}

/// Whether a status is worth a bounded refusal-body read.
#[must_use]
pub const fn is_refusal_snip_status(status: u16) -> bool {
    matches!(status, 202 | 403 | 405 | 429)
}

/// Whether a title and body name an interactive challenge.
#[must_use]
pub fn is_interactive_challenge(title_lower: &str, body_lower: &str) -> bool {
    INTERACTIVE_TITLE_MARKERS
        .iter()
        .any(|marker| title_lower.contains(marker))
        || INTERACTIVE_WIDGET_MARKERS
            .iter()
            .any(|marker| body_lower.contains(marker))
        || INTERACTIVE_TEXT_MARKERS
            .iter()
            .any(|marker| body_lower.contains(marker))
}

/// Whether a title and body name a script-completed verification wall.
#[must_use]
pub fn is_verification_wall(title_lower: &str, body_lower: &str) -> bool {
    VERIFICATION_MARKERS
        .iter()
        .any(|marker| title_lower.contains(marker) || body_lower.contains(marker))
        || SCRIPT_COMPLETED_BODY_MARKERS
            .iter()
            .any(|marker| body_lower.contains(marker))
}

/// Whether a response header names a script-completed wall.
#[must_use]
pub fn header_signal_is_challenge(name: &str, value: &str) -> bool {
    let name = name.to_ascii_lowercase();
    CHALLENGE_HEADER_SIGNALS.contains(&name.as_str())
        && value.trim().eq_ignore_ascii_case("challenge")
}

/// Classifies a bounded refusal body prefix.
#[must_use]
pub fn classify_refusal(title_lower: &str, body_lower: &str) -> Option<RefusalWall> {
    if let Some(marker) = NETWORK_BLOCK_MARKERS
        .iter()
        .find(|marker| body_lower.contains(**marker))
    {
        return Some(RefusalWall::Block(marker));
    }
    detect_lowered(title_lower, body_lower).map(RefusalWall::Challenge)
}

/// Builds the classified detail of a refused response.
#[must_use]
pub fn refusal_detail(wall: RefusalWall, status: u16) -> String {
    match wall {
        RefusalWall::Challenge(kind) => {
            format!(
                "challenge page detected ({}) on HTTP {status}",
                kind.as_str()
            )
        }
        RefusalWall::Block(marker) => format!("blocked by {marker} on HTTP {status}"),
    }
}

/// Whether a refusal detail names a challenge wall a browser may clear.
#[must_use]
pub fn detail_is_challenge_wall(detail: &str) -> bool {
    let Some(rest) = detail.strip_prefix(CHALLENGE_DETAIL_PREFIX) else {
        return false;
    };
    let Some((kind, tail)) = rest.split_once(") on HTTP ") else {
        return false;
    };
    CHALLENGE_KIND_NAMES.contains(&kind) && tail.parse::<u16>().is_ok()
}

/// Whether a refusal detail names a network refusal no browser can clear.
#[must_use]
pub fn detail_is_block_wall(detail: &str) -> bool {
    let Some(rest) = detail.strip_prefix(BLOCK_DETAIL_PREFIX) else {
        return false;
    };
    let Some((marker, tail)) = rest.split_once(" on HTTP ") else {
        return false;
    };
    NETWORK_BLOCK_MARKERS.contains(&marker) && tail.parse::<u16>().is_ok()
}

/// Extracts the document title from a bounded HTML prefix.
#[must_use]
pub fn extract_prefix_title(body: &str) -> Option<String> {
    let start = find_ascii(body, "<title")?;
    let open_end = body[start..].find('>')? + start + 1;
    let close = find_ascii(&body[open_end..], "</title")?;
    let title = body[open_end..open_end + close].trim();
    if title.is_empty() {
        None
    } else {
        Some(title.to_string())
    }
}

fn find_ascii(haystack: &str, needle: &str) -> Option<usize> {
    let haystack = haystack.as_bytes();
    let needle = needle.as_bytes();
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    (0..=haystack.len() - needle.len())
        .find(|&index| haystack[index..index + needle.len()].eq_ignore_ascii_case(needle))
}

fn detect_lowered(title: &str, body: &str) -> Option<ChallengeKind> {
    if is_anubis(body) {
        return Some(ChallengeKind::Anubis);
    }
    if is_altcha(body) {
        return Some(ChallengeKind::Altcha);
    }
    if is_interactive_challenge(title, body) {
        return Some(ChallengeKind::Interactive);
    }
    if is_verification_wall(title, body) {
        return Some(ChallengeKind::Verification);
    }
    None
}

fn is_anubis(body: &str) -> bool {
    const MARKERS: [&str; 4] = [
        "anubis_challenge",
        "anubis_version",
        "anubis_base_prefix",
        "anubis could not load its javascript",
    ];
    MARKERS.iter().any(|marker| body.contains(marker))
}

fn is_altcha(body: &str) -> bool {
    const MARKERS: [&str; 3] = [
        "captcha-wrap",
        "javascript is required to complete this challenge",
        "captcha/challenge",
    ];
    MARKERS.iter().any(|marker| body.contains(marker))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_each_family() {
        assert_eq!(
            detect(
                None,
                r#"<script id="anubis_challenge" type="application/json">{}</script>"#
            ),
            Some(ChallengeKind::Anubis)
        );
        assert_eq!(
            detect(
                None,
                "Anubis could not load its JavaScript. The server may be overloaded."
            ),
            Some(ChallengeKind::Anubis)
        );
        assert_eq!(
            detect(None, r#"<div class="captcha-wrap">challenge</div>"#),
            Some(ChallengeKind::Altcha)
        );
        assert_eq!(
            detect(None, "JavaScript is required to complete this challenge"),
            Some(ChallengeKind::Altcha)
        );
        assert_eq!(
            detect(None, r#"<div class="cf-turnstile"></div>"#),
            Some(ChallengeKind::Interactive)
        );
        assert_eq!(
            detect(Some("Just a moment..."), "<html><body></body></html>"),
            Some(ChallengeKind::Verification)
        );
    }

    #[test]
    fn leaves_ordinary_pages_alone() {
        assert_eq!(
            detect(
                Some("Rust Programming Language"),
                "<html><body>Rust is fast.</body></html>"
            ),
            None
        );
        assert_eq!(detect(None, "# Heading\n\nOrdinary markdown body."), None);
        assert_eq!(detect(None, "Please wait while the page loads."), None);
        assert_eq!(
            detect(Some("Loading"), "<html><body>Loading...</body></html>"),
            None
        );
    }

    #[test]
    fn a_script_completed_shell_is_not_an_interactive_challenge() {
        for marker in SCRIPT_COMPLETED_BODY_MARKERS {
            let body = format!("<html><body><div id=\"{marker}\"></div></body></html>");
            assert_eq!(
                detect(None, &body),
                Some(ChallengeKind::Verification),
                "{marker} alone is script-completed"
            );
        }
    }

    #[test]
    fn a_widget_marker_keeps_the_page_interactive() {
        for marker in INTERACTIVE_WIDGET_MARKERS {
            let body = format!("<html><body><div class=\"{marker}\"></div></body></html>");
            assert_eq!(
                detect(None, &body),
                Some(ChallengeKind::Interactive),
                "{marker} needs a human"
            );
        }
    }

    #[test]
    fn a_widget_beside_a_script_completed_shell_stays_interactive() {
        let body =
            "<html><body><div id=\"cf-chl\"></div><div class=\"cf-turnstile\"></div></body></html>";
        assert_eq!(detect(None, body), Some(ChallengeKind::Interactive));
    }

    #[test]
    fn browser_gated_statuses_are_the_two_the_origins_serve_to_clients() {
        for gated in [429, 500, 502, 503, 599] {
            assert!(is_browser_gated_status(gated), "{gated} must be gated");
        }
        for refused in [200, 201, 202, 301, 401, 402, 403, 404, 418, 600] {
            assert!(
                !is_browser_gated_status(refused),
                "{refused} must never be a reason to render"
            );
        }
    }

    #[test]
    fn html_gate_and_warning_shape() {
        assert_eq!(detect_html(false, None, b"anubis_challenge"), None);
        assert_eq!(
            detect_html(true, None, b"anubis_challenge"),
            Some(ChallengeKind::Anubis)
        );
        let rendered = warnings(Some(ChallengeKind::Anubis));
        assert_eq!(rendered.len(), 1);
        assert_eq!(
            rendered[0].code,
            crate::core::warning::WarningCode::FetchChallengePage
        );
        assert_eq!(rendered[0].code.as_str(), "fetch_challenge_page");
        assert!(rendered[0].message.contains("anubis"));
        assert!(warnings(None).is_empty());
    }

    #[test]
    fn family_names_are_stable() {
        assert_eq!(ChallengeKind::Anubis.as_str(), "anubis");
        assert_eq!(ChallengeKind::Altcha.as_str(), "altcha");
        assert_eq!(ChallengeKind::Interactive.as_str(), "interactive");
        assert_eq!(ChallengeKind::Verification.as_str(), "verification");
    }

    #[test]
    fn a_refusal_is_classified_from_its_body() {
        let block = classify_refusal(
            "403 - Forbidden",
            "sorry your network appears to be sending automated queries",
        );
        assert_eq!(block, Some(RefusalWall::Block(NETWORK_BLOCK_MARKERS[0])));
        assert_eq!(
            classify_refusal("just a moment...", "<html><body>wait</body></html>"),
            Some(RefusalWall::Challenge(ChallengeKind::Verification))
        );
        assert_eq!(classify_refusal("forbidden", "access denied"), None);
    }

    #[test]
    fn a_refusal_detail_round_trips_to_its_classification() {
        for kind in [
            ChallengeKind::Anubis,
            ChallengeKind::Altcha,
            ChallengeKind::Interactive,
            ChallengeKind::Verification,
        ] {
            let detail = refusal_detail(RefusalWall::Challenge(kind), 403);
            assert!(detail_is_challenge_wall(&detail), "{detail}");
            assert!(!detail_is_block_wall(&detail), "{detail}");
        }
        let detail = refusal_detail(RefusalWall::Block(NETWORK_BLOCK_MARKERS[0]), 403);
        assert!(detail_is_block_wall(&detail), "{detail}");
        assert!(!detail_is_challenge_wall(&detail), "{detail}");
    }

    #[test]
    fn an_unclassified_detail_names_no_wall() {
        assert!(!detail_is_challenge_wall(""));
        assert!(!detail_is_block_wall(""));
        assert!(!detail_is_challenge_wall("challenge"));
        assert!(!detail_is_challenge_wall(
            "challenge page detected (unknown) on HTTP 403"
        ));
        assert!(!detail_is_challenge_wall(
            "challenge page detected (interactive) on HTTP"
        ));
        assert!(!detail_is_block_wall(
            "blocked by something else on HTTP 403"
        ));
        assert!(!detail_is_block_wall(
            "blocked by your network appears to be sending automated queries"
        ));
    }

    #[test]
    fn only_the_named_headers_signal_a_challenge() {
        for name in CHALLENGE_HEADER_SIGNALS {
            assert!(header_signal_is_challenge(name, "challenge"), "{name}");
            assert!(header_signal_is_challenge(name, " Challenge "), "{name}");
        }
        assert!(!header_signal_is_challenge("cf-mitigated", "captcha"));
        assert!(!header_signal_is_challenge("content-type", "challenge"));
    }

    #[test]
    fn a_prefix_title_is_bounded_and_case_insensitive() {
        assert_eq!(
            extract_prefix_title("<html><head><TITLE>Just a moment...</TITLE></head></html>"),
            Some("Just a moment...".to_string())
        );
        assert_eq!(
            extract_prefix_title("<html><body>no title</body></html>"),
            None
        );
        assert_eq!(
            extract_prefix_title("<html><head><title>  </title></head></html>"),
            None
        );
    }
}
