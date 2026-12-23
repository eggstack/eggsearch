//! URL canonicalization for stable identity hashing.
//! See `architecture/core.md`.

/// Canonicalize URLs for stable identity: lowercase scheme/host, drop `www.`, default ports, fragments and trailing path slashes, normalize percent-encoding, and preserve query parameters.
/// This is intentionally conservative, not a general-purpose URL normalizer.
pub fn canonicalize_url(url: &str) -> String {
    let url = url.trim();

    let (scheme, rest) = if let Some(pos) = url.find("://") {
        (url[..pos].to_ascii_lowercase(), &url[pos + 3..])
    } else {
        // No scheme — treat as path-only
        return normalize_path(url);
    };

    let (authority, path_query_frag) = if let Some(slash_pos) = rest.find('/') {
        (&rest[..slash_pos], &rest[slash_pos..])
    } else {
        // No slash after authority: entire rest is authority.
        // Split fragment and query from authority — pick the earliest delimiter.
        let authority = {
            let q = rest.find('?');
            let h = rest.find('#');
            let end = match (q, h) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                _ => None,
            };
            if let Some(pos) = end {
                &rest[..pos]
            } else {
                rest
            }
        };
        let suffix = &rest[authority.len()..];
        (authority, suffix)
    };

    // Lowercase only the host portion of the authority, preserving
    // case-sensitive userinfo (usernames and passwords).
    let authority = if let Some(at_pos) = authority.rfind('@') {
        let (userinfo, host_port) = authority.split_at(at_pos);
        let host_port = host_port[1..].to_ascii_lowercase();
        format!("{userinfo}@{host_port}")
    } else {
        authority.to_ascii_lowercase()
    };

    let authority = if let Some(at_pos) = authority.rfind('@') {
        let (userinfo, host_port) = authority.split_at(at_pos);
        let host_port = host_port[1..]
            .strip_prefix("www.")
            .unwrap_or(&host_port[1..]);
        format!("{userinfo}@{host_port}")
    } else {
        authority
            .strip_prefix("www.")
            .unwrap_or(&authority)
            .to_string()
    };

    let authority = strip_default_port(&authority, &scheme);

    let path_query_frag = if let Some(hash_pos) = path_query_frag.find('#') {
        &path_query_frag[..hash_pos]
    } else {
        path_query_frag
    };

    // Normalize percent-encoding in path and query: decode unreserved
    // chars and re-encode with consistent casing.
    let path_query_frag = normalize_percent_encoding(path_query_frag);

    let path_query_frag = {
        let (path, query) = if let Some(qpos) = path_query_frag.find('?') {
            (&path_query_frag[..qpos], &path_query_frag[qpos..])
        } else {
            (path_query_frag.as_str(), "")
        };
        let trimmed = path.trim_end_matches('/');
        if trimmed.is_empty() {
            format!("/{query}")
        } else {
            format!("{trimmed}{query}")
        }
    };

    format!("{scheme}://{authority}{path_query_frag}")
}

/// Strip default port from a host string.
fn strip_default_port(host: &str, scheme: &str) -> String {
    let default_port = match scheme {
        "http" => "80",
        "https" => "443",
        _ => return host.to_string(),
    };
    let host_start = host.rfind('@').map_or(0, |pos| pos + 1);
    let host_port = &host[host_start..];
    let Some(port_start) = host_port.rfind(':') else {
        return host.to_string();
    };
    if &host_port[port_start + 1..] != default_port {
        return host.to_string();
    }
    format!("{}{}", &host[..host_start], &host_port[..port_start])
}

/// Normalize percent-encoding in a URL path+query string.
///
/// Decodes unreserved characters (alphanumerics, `-`, `.`, `_`, `~`)
/// and re-encodes the path portion with consistent hex casing. This
/// ensures `%41` and `A` produce the same canonical form. Reserved
/// characters and their encodings (e.g. `%2F` for `/`) are left as-is.
fn normalize_percent_encoding(path_query: &str) -> String {
    let (path, query) = if let Some(qpos) = path_query.find('?') {
        (&path_query[..qpos], &path_query[qpos..])
    } else {
        (path_query, "")
    };

    // Decode only unreserved characters in the path, preserving
    // reserved encodings like %2F (encoded slash).
    let decoded = decode_unreserved(path);
    let normalized = percent_encode_path(&decoded);
    let normalized_query = normalize_percent_encoding_component(query);

    format!("{normalized}{normalized_query}")
}

fn normalize_percent_encoding_component(component: &str) -> String {
    let bytes = component.as_bytes();
    let mut result = String::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                let byte = hi * 16 + lo;
                if is_unreserved(byte) {
                    result.push(byte as char);
                } else {
                    result.push('%');
                    result.push(hex_digit(hi));
                    result.push(hex_digit(lo));
                }
                i += 3;
                continue;
            }
        }
        if let Some(ch) = component[i..].chars().next() {
            if ch.is_ascii() {
                result.push(ch);
            } else {
                let mut bytes = [0; 4];
                for byte in ch.encode_utf8(&mut bytes).as_bytes() {
                    result.push('%');
                    result.push_str(&format!("{byte:02X}"));
                }
            }
            i += ch.len_utf8();
        } else {
            result.push('\u{FFFD}');
            i += 1;
        }
    }
    result
}

fn hex_digit(value: u8) -> char {
    char::from_digit(value as u32, 16)
        .unwrap_or('F')
        .to_ascii_uppercase()
}

/// Decode only unreserved percent-encoded characters in a string.
///
/// Unreserved characters: `A-Z`, `a-z`, `0-9`, `-`, `.`, `_`, `~`.
/// Reserved characters and their encodings (e.g. `%2F` for `/`) are
/// left as-is to preserve resource identity. Operates on bytes so raw
/// multi-byte UTF-8 passes through unchanged.
fn decode_unreserved(input: &str) -> Vec<u8> {
    let bytes = input.as_bytes();
    let mut result = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = hex_val(bytes[i + 1]);
            let lo = hex_val(bytes[i + 2]);
            if let (Some(h), Some(l)) = (hi, lo) {
                let byte = h * 16 + l;
                if is_unreserved(byte) {
                    result.push(byte);
                    i += 3;
                    continue;
                }
            }
        }
        result.push(bytes[i]);
        i += 1;
    }
    result
}

/// Check if a byte is an unreserved URL character.
fn is_unreserved(byte: u8) -> bool {
    matches!(byte,
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~'
    )
}

/// Convert a hex ASCII character to its numeric value.
fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

/// Percent-encode a path byte string, encoding all bytes except
/// unreserved characters, `/` (path separator), and existing
/// percent-encoded sequences (`%XX`).
///
/// This produces a canonical percent-encoding form: unreserved chars
/// are literal, hex digits are lowercase, path separators are
/// preserved, and already-encoded sequences are left as-is. Raw
/// multi-byte UTF-8 is encoded once (byte-wise), matching the
/// encoding of the same text supplied pre-encoded.
fn percent_encode_path(path: &[u8]) -> String {
    let mut result = String::with_capacity(path.len());
    let mut i = 0;
    while i < path.len() {
        if path[i] == b'%'
            && i + 2 < path.len()
            && hex_val(path[i + 1]).is_some()
            && hex_val(path[i + 2]).is_some()
        {
            result.push('%');
            result.push(path[i + 1].to_ascii_uppercase() as char);
            result.push(path[i + 2].to_ascii_uppercase() as char);
            i += 3;
        } else if matches!(path[i],
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9'
            | b'-' | b'.' | b'_' | b'~' | b'/'
        ) {
            result.push(path[i] as char);
            i += 1;
        } else {
            result.push('%');
            result.push_str(&format!("{:02X}", path[i]));
            i += 1;
        }
    }
    result
}

/// Normalize a path-only string (no scheme).
fn normalize_path(path: &str) -> String {
    let path = path.trim();
    let path = if let Some(pos) = path.find('#') {
        &path[..pos]
    } else {
        path
    };
    // Split path from query before trimming trailing slash so that
    // slashes inside the query value are preserved.
    let (path, query) = if let Some(qpos) = path.find('?') {
        (&path[..qpos], &path[qpos..])
    } else {
        (path, "")
    };
    let trimmed = path.trim_end_matches('/');
    let combined = if trimmed.is_empty() {
        format!("/{query}")
    } else {
        format!("{trimmed}{query}")
    };
    normalize_percent_encoding(&combined)
}
