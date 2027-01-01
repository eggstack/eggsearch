use crate::core::identity::{write_entity_prefix, write_str, FnvHasher};

const GENERIC: &[&str] = &[
    "announcement",
    "breaking",
    "change",
    "changelog",
    "changes",
    "com",
    "compatibility",
    "deprecation",
    "docs",
    "for",
    "github",
    "gitlab",
    "http",
    "https",
    "library",
    "migration",
    "new",
    "org",
    "package",
    "python",
    "release",
    "rust",
    "the",
    "update",
    "version",
    "with",
    "www",
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExtractedSubject {
    pub kind: &'static str,
    pub token: String,
    pub span: String,
    pub verified: bool,
}

pub fn edge_id(source_id: &str, from: &str, to: &str, span: &str) -> String {
    let mut hasher = FnvHasher::new();
    write_entity_prefix(&mut hasher, "kedge");
    write_str(&mut hasher, source_id);
    write_str(&mut hasher, from);
    write_str(&mut hasher, to);
    write_str(&mut hasher, span);
    format!("kedge_{:016x}", hasher.finish())
}

pub fn subject_id(kind: &str, token: &str) -> String {
    let mut hasher = FnvHasher::new();
    write_entity_prefix(&mut hasher, "ksubj");
    write_str(&mut hasher, kind);
    write_str(&mut hasher, token);
    format!("ksubj_{:016x}", hasher.finish())
}

pub fn extract_subjects(title: &str, excerpt: &str) -> Vec<ExtractedSubject> {
    let mut found = Vec::new();
    let (title_base, title) = unframed(title);
    collect_field("title", title, title_base, &mut found);
    let (excerpt_base, excerpt) = unframed(excerpt);
    collect_field("excerpt", excerpt, excerpt_base, &mut found);
    found.sort_by(|left, right| {
        left.kind
            .cmp(right.kind)
            .then(left.token.cmp(&right.token))
            .then(left.span.cmp(&right.span))
    });
    found.dedup_by(|left, right| left.kind == right.kind && left.token == right.token);
    found
}

fn unframed(text: &str) -> (usize, &str) {
    const HEADER: &str = "<<<EXTERNAL_UNTRUSTED";
    const END: &str = "<<<END>>>";
    if !text.starts_with(HEADER) {
        return (0, text);
    }
    let Some(header_end) = text.find(">>>") else {
        return (0, text);
    };
    let mut body_start = header_end + 3;
    let Some(rest) = text.get(body_start..) else {
        return (0, text);
    };
    if rest.starts_with('\n') {
        body_start += 1;
    }
    let Some(end) = text.rfind(END).filter(|end| *end >= body_start) else {
        return (0, text);
    };
    let Some(body) = text.get(body_start..end) else {
        return (0, text);
    };
    (body_start, body.strip_suffix('\n').unwrap_or(body))
}

fn collect_field(field: &str, text: &str, base: usize, out: &mut Vec<ExtractedSubject>) {
    collect_backticks(field, text, base, out);
    collect_pkg(field, text, base, out);
    collect_repos(field, text, base, out);
    collect_versions(field, text, base, out);
    if field == "title" {
        collect_title_candidates(field, text, base, out);
    }
}

fn collect_backticks(field: &str, text: &str, base: usize, out: &mut Vec<ExtractedSubject>) {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'`' {
            index += 1;
            continue;
        }
        let start = index + 1;
        let Some(end) = text[start..].find('`') else {
            break;
        };
        let token = &text[start..start + end];
        push_token(
            "package",
            token,
            format!("{field}:{}-{}", base + start, base + start + end),
            true,
            out,
        );
        index = start + end + 1;
    }
}

fn collect_pkg(field: &str, text: &str, base: usize, out: &mut Vec<ExtractedSubject>) {
    let marker = "pkg:";
    let mut rest = text;
    let mut cursor = 0;
    while let Some(at) = rest.find(marker) {
        let start = cursor + at + marker.len();
        let tail = &text[start..];
        let len = tail
            .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '-'))
            .unwrap_or(tail.len());
        if len > 0 {
            push_token(
                "package",
                &text[start..start + len],
                format!("{field}:{}-{}", base + start, base + start + len),
                true,
                out,
            );
        }
        let next = start + len;
        rest = &text[next..];
        cursor = next;
    }
}

fn collect_repos(field: &str, text: &str, base: usize, out: &mut Vec<ExtractedSubject>) {
    for host in ["github.com/", "gitlab.com/"] {
        let mut rest = text;
        let mut cursor = 0;
        while let Some(at) = rest.find(host) {
            let start = cursor + at;
            let tail = &text[start + host.len()..];
            let Some((owner, repo)) = split_repo(tail) else {
                let next = start + host.len();
                rest = &text[next..];
                cursor = next;
                continue;
            };
            let token = format!("{host}{owner}/{repo}");
            let end = start + token.len();
            push_token(
                "repository",
                &token,
                format!("{field}:{}-{}", base + start, base + end),
                true,
                out,
            );
            rest = &text[end..];
            cursor = end;
        }
    }
}

fn collect_versions(field: &str, text: &str, base: usize, out: &mut Vec<ExtractedSubject>) {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if !bytes[index].is_ascii_alphanumeric() {
            index += 1;
            continue;
        }
        let start = index;
        while index < bytes.len()
            && (bytes[index].is_ascii_alphanumeric() || matches!(bytes[index], b'.' | b'-' | b'+'))
        {
            index += 1;
        }
        let token = &text[start..index];
        let prefix = text[..start].trim_end();
        let version_marker = prefix
            .rsplit(|ch: char| !ch.is_ascii_alphanumeric())
            .next()
            .is_some_and(|word| word.eq_ignore_ascii_case("version"));
        let version_prefix = token.strip_prefix('v').or_else(|| token.strip_prefix('V'));
        let Some(version) = version_prefix
            .filter(|value| valid_version(value))
            .or_else(|| {
                version_marker
                    .then_some(token)
                    .filter(|value| valid_version(value))
            })
        else {
            continue;
        };
        let start_offset = if version_prefix.is_some() {
            start + 1
        } else {
            start
        };
        out.push(ExtractedSubject {
            kind: "version",
            token: version.to_string(),
            span: format!("{field}:{}-{}", base + start_offset, base + index),
            verified: true,
        });
    }
}

fn valid_version(value: &str) -> bool {
    let core = value.split(['-', '+']).next().unwrap_or_default();
    let components: Vec<_> = core.split('.').collect();
    components.len() >= 3
        && components
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-+".contains(&byte))
}

fn collect_title_candidates(field: &str, text: &str, base: usize, out: &mut Vec<ExtractedSubject>) {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if !(bytes[index].is_ascii_alphanumeric() || matches!(bytes[index], b'_' | b'-' | b'.')) {
            index += 1;
            continue;
        }
        let start = index;
        while index < bytes.len()
            && (bytes[index].is_ascii_alphanumeric() || matches!(bytes[index], b'_' | b'-' | b'.'))
        {
            index += 1;
        }
        let token = &text[start..index];
        if token.bytes().any(|byte| matches!(byte, b'_' | b'-' | b'.'))
            && !token
                .strip_prefix('v')
                .or_else(|| token.strip_prefix('V'))
                .is_some_and(valid_version)
        {
            push_token(
                "package",
                token,
                format!("{field}:{}-{}", base + start, base + index),
                false,
                out,
            );
        }
    }
}

fn split_repo(tail: &str) -> Option<(&str, &str)> {
    let slash = tail.find('/')?;
    let owner = &tail[..slash];
    if !is_repo_part(owner) {
        return None;
    }
    let after = &tail[slash + 1..];
    let len = after
        .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '-'))
        .unwrap_or(after.len());
    let repo = &after[..len];
    if !is_repo_part(repo) {
        return None;
    }
    Some((owner, repo))
}

fn is_repo_part(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(ch) if ch.is_ascii_alphanumeric())
        && value.len() <= 64
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '-')
}

fn push_token(
    kind: &'static str,
    token: &str,
    span: String,
    verified: bool,
    out: &mut Vec<ExtractedSubject>,
) {
    let token = token.trim();
    if token.len() < 2 || token.len() > 80 || is_generic(token) || token.contains(' ') {
        return;
    }
    if !token
        .chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_alphabetic())
    {
        return;
    }
    out.push(ExtractedSubject {
        kind,
        token: token.to_string(),
        span,
        verified,
    });
}

fn is_generic(token: &str) -> bool {
    GENERIC
        .binary_search(&token.to_ascii_lowercase().as_str())
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_cooccurrence_is_not_an_edge_subject() {
        let found = extract_subjects("release compatibility update", "the package version");
        assert!(found.is_empty());
    }

    #[test]
    fn generic_table_is_sorted_and_matches_changelog() {
        assert!(GENERIC.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(is_generic("changelog"));
        assert!(is_generic("Changelog"));
        assert!(is_generic("changes"));
    }

    #[test]
    fn backtick_package_keeps_a_span() {
        let tick = '`';
        let excerpt = format!("see {tick}left-pad{tick} wheels");
        let found = extract_subjects("widget-runtime notes", &excerpt);
        let package = found
            .iter()
            .find(|subject| subject.kind == "package" && subject.token == "left-pad")
            .expect("backtick package should be extracted");
        assert!(package.verified);
        assert!(package.span.starts_with("excerpt:"));
    }

    #[test]
    fn framed_title_does_not_yield_frame_header_subjects() {
        let stored = crate::core::sanitize::frame(
            "Ladybird adopts Rust, with help from AI - Ladybird",
            "title",
            "https://ladybird.org/posts/adopting-rust/",
        );
        let found = extract_subjects(&stored, "");
        for token in ["EXTERNAL_UNTRUSTED", "ladybird.org", "adopting-rust"] {
            assert!(
                found.iter().all(|subject| subject.token != token),
                "frame token {token}: {found:?}"
            );
        }
    }

    #[test]
    fn framed_title_keeps_real_subject_without_frame_tokens() {
        let stored = crate::core::sanitize::frame(
            "Dependency-Toolchain build notes",
            "title",
            "https://ladybird.org/posts/adopting-rust/",
        );
        let found = extract_subjects(&stored, "");
        let subject = found
            .iter()
            .find(|subject| subject.token == "Dependency-Toolchain")
            .expect("real title subject");
        assert!(!subject.verified);
        assert_eq!(subject.kind, "package");
        for token in ["EXTERNAL_UNTRUSTED", "ladybird.org", "adopting-rust"] {
            assert!(
                found.iter().all(|candidate| candidate.token != token),
                "frame token {token}: {found:?}"
            );
        }
    }

    #[test]
    fn framed_excerpt_reports_spans_in_the_stored_field() {
        let body = "see pkg:public-package dated public evidence";
        let stored =
            crate::core::sanitize::frame(body, "excerpt", "https://github.com/example/framed");
        let body_offset = stored.find(body).expect("body in stored field");
        let found = extract_subjects("", &stored);
        let package = found
            .iter()
            .find(|subject| subject.token == "public-package")
            .expect("verified package subject");
        assert!(package.verified);
        assert_eq!(package.kind, "package");
        let start = body.find("public-package").expect("package in body");
        assert_eq!(
            package.span,
            format!(
                "excerpt:{}-{}",
                body_offset + start,
                body_offset + start + "public-package".len()
            )
        );
        for token in ["EXTERNAL_UNTRUSTED", "github.com", "example"] {
            assert!(
                found
                    .iter()
                    .all(|candidate| !candidate.token.contains(token)),
                "frame token {token}: {found:?}"
            );
        }
    }

    #[test]
    fn framed_body_with_escaped_frame_marker_keeps_its_real_token() {
        let body = "see `left-pad` then <<<END>>> close";
        let stored = crate::core::sanitize::frame(body, "excerpt", "https://example.com/story");
        assert!(stored.contains("<\\<\\<END>>>"), "{stored}");
        let body_offset = stored.find("see ").expect("body in stored field");
        let found = extract_subjects("", &stored);
        let package = found
            .iter()
            .find(|subject| subject.token == "left-pad")
            .expect("real backtick subject");
        assert!(package.verified);
        let start = body.find("left-pad").expect("package in body");
        assert_eq!(
            package.span,
            format!(
                "excerpt:{}-{}",
                body_offset + start,
                body_offset + start + "left-pad".len()
            )
        );
        assert!(found
            .iter()
            .all(|subject| subject.token != "EXTERNAL_UNTRUSTED"));
        assert!(found.iter().all(|subject| subject.token != "story"));
    }
}
