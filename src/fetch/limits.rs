//! Fetch limits and URL validation.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::str::FromStr;

use url::Url;

use super::types::FetchError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AddressClass {
    Loopback,
    Private,
    LinkLocal,
    CarrierGradeNat,
    Documentation,
    Multicast,
    Reserved,
    Public,
}

fn classify_ipv4(v4: Ipv4Addr) -> AddressClass {
    if v4.is_loopback() {
        return AddressClass::Loopback;
    }
    if v4.is_link_local() {
        return AddressClass::LinkLocal;
    }
    if v4.is_unspecified() {
        return AddressClass::Reserved;
    }
    let o = v4.octets();
    let octet0 = o[0];
    if octet0 == 0 {
        return AddressClass::Reserved;
    }
    if octet0 == 10 {
        return AddressClass::Private;
    }
    if octet0 == 100 && (o[1] & 0b1100_0000) == 0b0100_0000 {
        return AddressClass::CarrierGradeNat;
    }
    if octet0 == 127 {
        return AddressClass::Loopback;
    }
    if octet0 == 169 && o[1] == 254 {
        return AddressClass::LinkLocal;
    }
    if octet0 == 172 && (o[1] & 0b1111_0000) == 16 {
        return AddressClass::Private;
    }
    if octet0 == 192 && o[1] == 0 && o[2] == 0 {
        return AddressClass::Reserved;
    }
    if octet0 == 192 && o[1] == 0 && o[2] == 2 {
        return AddressClass::Documentation;
    }
    if octet0 == 192 && o[1] == 88 && o[2] == 99 {
        return AddressClass::Reserved;
    }
    if octet0 == 192 && o[1] == 168 {
        return AddressClass::Private;
    }
    if octet0 == 198 && (o[1] & 0b1111_1110) == 18 {
        return AddressClass::Reserved;
    }
    if octet0 == 198 && o[1] == 51 && o[2] == 100 {
        return AddressClass::Documentation;
    }
    if octet0 == 203 && o[1] == 0 && o[2] == 113 {
        return AddressClass::Documentation;
    }
    if (224..=239).contains(&octet0) {
        return AddressClass::Multicast;
    }
    if octet0 >= 240 {
        return AddressClass::Reserved;
    }
    AddressClass::Public
}

fn classify_ipv6(v6: Ipv6Addr) -> AddressClass {
    if v6.is_loopback() {
        return AddressClass::Loopback;
    }
    if v6.is_unspecified() {
        return AddressClass::Reserved;
    }
    if v6.is_multicast() {
        return AddressClass::Multicast;
    }
    let segments = v6.segments();
    let seg0 = segments[0];
    let seg1 = segments[1];
    if (seg0 & 0xfe00) == 0xfc00 {
        return AddressClass::Private;
    }
    if (seg0 & 0xffc0) == 0xfec0 {
        return AddressClass::Private;
    }
    if (seg0 & 0xffc0) == 0xfe80 {
        return AddressClass::LinkLocal;
    }
    if seg0 == 0x0064 && seg1 == 0xff9b {
        if segments[2] == 1 {
            return AddressClass::Private;
        }
        if segments[2..=5].iter().all(|segment| *segment == 0) {
            let octets = v6.octets();
            return classify_ipv4(Ipv4Addr::new(
                octets[12], octets[13], octets[14], octets[15],
            ));
        }
    }
    if let Some(v4) = ipv4_mapped_from_v6(v6) {
        return classify_ipv4(v4);
    }
    if let Some(v4) = ipv4_compatible_from_v6(v6) {
        return classify_ipv4(v4);
    }
    if seg0 == 0x2001 && seg1 == 0x0db8 {
        return AddressClass::Documentation;
    }
    if seg0 == 0x2001 && seg1 == 0x0002 {
        return AddressClass::Reserved;
    }
    if seg0 == 0x2001 && seg1 == 0x0000 {
        return AddressClass::Reserved;
    }
    if seg0 == 0x2002 {
        return AddressClass::Reserved;
    }
    AddressClass::Public
}

pub(crate) fn classify_ip(ip: IpAddr) -> AddressClass {
    match ip {
        IpAddr::V4(v4) => classify_ipv4(v4),
        IpAddr::V6(v6) => classify_ipv6(v6),
    }
}

pub(crate) fn is_allowed_by_policy(
    class: AddressClass,
    allow_localhost: bool,
    allow_private_network: bool,
) -> bool {
    match class {
        AddressClass::Public => true,
        AddressClass::Loopback => allow_localhost,
        AddressClass::Private
        | AddressClass::LinkLocal
        | AddressClass::CarrierGradeNat
        | AddressClass::Documentation
        | AddressClass::Multicast
        | AddressClass::Reserved => allow_private_network,
    }
}

/// Limits for a fetch operation.
#[derive(Clone, Debug)]
pub struct FetchLimits {
    /// Maximum URL length in bytes.
    pub max_url_len: usize,
    /// Maximum content size in bytes.
    pub max_bytes: usize,
    /// Maximum character count for extracted text.
    pub max_chars_default: usize,
    /// Maximum character count cap.
    pub max_chars_cap: usize,
    /// Request timeout in milliseconds; DNS resolution can consume about half of short budgets.
    pub timeout_ms: u64,
    /// Maximum redirect count.
    pub redirect_limit: usize,
    /// Whether to allow private network access.
    pub allow_private_network: bool,
    /// Whether to allow localhost.
    pub allow_localhost: bool,
    /// Whether PDF text extraction is enabled.
    pub pdf_enabled: bool,
    /// Whether container-document extraction is enabled. Only consulted
    /// when the `documents` feature is compiled in.
    pub documents_enabled: bool,
    /// Maximum number of PDF pages to attempt extracting.
    pub pdf_max_pages: usize,
    /// Maximum characters to extract per PDF page.
    pub pdf_max_chars_per_page: usize,
    /// Maximum total characters to extract from PDF.
    pub pdf_max_total_chars: usize,
    /// Maximum PDF body size when Content-Type or the URL path identifies a PDF.
    /// Magic-only detection uses `max_bytes` because the cap is chosen before reading the body.
    pub pdf_max_bytes: usize,
    /// Maximum decompressed PDF size, measured over the whole document before parsing.
    pub pdf_max_decompressed_bytes: usize,
}

impl Default for FetchLimits {
    fn default() -> Self {
        Self {
            max_url_len: 8192,
            max_bytes: 2_000_000,
            max_chars_default: 12000,
            max_chars_cap: 50000,
            timeout_ms: 8000,
            redirect_limit: 5,
            allow_private_network: false,
            allow_localhost: false,
            pdf_enabled: cfg!(feature = "pdf"),
            documents_enabled: cfg!(feature = "documents"),
            pdf_max_pages: 25,
            pdf_max_chars_per_page: 12000,
            pdf_max_total_chars: 50000,
            pdf_max_bytes: 16_777_216,
            pdf_max_decompressed_bytes: 67_108_864,
        }
    }
}

impl FetchLimits {
    /// Magic-only PDF detection cannot select a larger cap after body reading begins.
    pub(crate) fn body_cap(&self, is_pdf: bool, is_document: bool) -> usize {
        if is_pdf {
            self.pdf_max_bytes
        } else if is_document {
            self.max_bytes.min(16_777_216)
        } else {
            self.max_bytes
        }
    }
}

/// Validate URL shape and obvious address literals without DNS resolution.
/// Full DNS/IP validation is provided by [`validate_fetch_target`].
pub fn validate_url(url_str: &str, limits: &FetchLimits) -> Result<Url, FetchError> {
    if url_str.trim().is_empty() {
        return Err(FetchError::InvalidUrl("URL must not be empty".into()));
    }

    let url =
        Url::parse(url_str).map_err(|e| FetchError::InvalidUrl(format!("invalid URL: {e}")))?;

    match url.scheme() {
        "http" | "https" => {}
        "file" => {
            return Err(FetchError::UnsupportedScheme(
                "file:// URLs are not supported".into(),
            ));
        }
        other => {
            return Err(FetchError::UnsupportedScheme(format!(
                "scheme '{other}' is not supported (only http/https allowed)"
            )));
        }
    }

    if url_str.len() > limits.max_url_len {
        return Err(FetchError::UrlTooLong(url_str.len(), limits.max_url_len));
    }

    if !url.username().is_empty() || url.password().is_some() {
        return Err(FetchError::EmbeddedCredentialsBlocked(format!(
            "URL contains embedded credentials: {}",
            url.host_str().unwrap_or("unknown")
        )));
    }

    if let Some(host_str) = url.host_str() {
        let host_normalized = normalize_hostname(host_str);
        if host_normalized == "localhost" {
            if !limits.allow_localhost {
                return Err(FetchError::PrivateNetworkBlocked(format!(
                    "localhost access is disabled: {host_normalized}"
                )));
            }
        } else {
            let ip_str = host_str
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .unwrap_or(host_str)
                .split('%')
                .next()
                .unwrap_or(host_str);
            if let Ok(ip) = IpAddr::from_str(ip_str) {
                let class = classify_ip(ip);
                if !is_allowed_by_policy(
                    class,
                    limits.allow_localhost,
                    limits.allow_private_network,
                ) {
                    return Err(FetchError::PrivateNetworkBlocked(format!(
                        "address not allowed by policy: {ip}"
                    )));
                }
            } else if let Some(error) = hostname_block_error(host_str, limits.allow_private_network)
            {
                return Err(error);
            }
        }
    }

    Ok(url)
}

/// Validate the initial fetch target and every redirect, pinning each attempt to the validated DNS result.
pub async fn validate_fetch_target(url: &Url, limits: &FetchLimits) -> Result<(), FetchError> {
    validate_fetch_target_with_resolved_addrs(url, limits)
        .await
        .map(|_| ())
}

pub(crate) async fn validate_fetch_target_with_resolved_addrs(
    url: &Url,
    limits: &FetchLimits,
) -> Result<Option<Vec<SocketAddr>>, FetchError> {
    match url.scheme() {
        "http" | "https" => {}
        other => {
            return Err(FetchError::UnsupportedScheme(format!(
                "scheme '{other}' is not supported (only http/https allowed)"
            )));
        }
    }

    if url.as_str().len() > limits.max_url_len {
        return Err(FetchError::UrlTooLong(
            url.as_str().len(),
            limits.max_url_len,
        ));
    }

    if !url.username().is_empty() || url.password().is_some() {
        return Err(FetchError::EmbeddedCredentialsBlocked(format!(
            "URL contains embedded credentials: {}",
            url.host_str().unwrap_or("unknown")
        )));
    }

    if let Some(host_str) = url.host_str() {
        let host_normalized = normalize_hostname(host_str);
        if host_normalized == "localhost" {
            if !limits.allow_localhost {
                return Err(FetchError::PrivateNetworkBlocked(format!(
                    "localhost access is disabled: {host_normalized}"
                )));
            }
        } else {
            let ip_str = host_str
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .unwrap_or(host_str)
                .split('%')
                .next()
                .unwrap_or(host_str);
            if let Ok(ip) = IpAddr::from_str(ip_str) {
                let class = classify_ip(ip);
                if !is_allowed_by_policy(
                    class,
                    limits.allow_localhost,
                    limits.allow_private_network,
                ) {
                    return Err(FetchError::PrivateNetworkBlocked(format!(
                        "address not allowed by policy: {ip}"
                    )));
                }
            } else if let Some(error) = hostname_block_error(host_str, limits.allow_private_network)
            {
                return Err(error);
            }
        }
    }

    let host = match url.host_str() {
        Some(h) if !h.is_empty() => h.to_string(),
        _ => return Ok(None),
    };

    let port = url.port_or_known_default().unwrap_or(match url.scheme() {
        "https" => 443,
        _ => 80,
    });

    let addrs = if let Some(addrs) = localhost_loopback_addrs(&host, port) {
        addrs
    } else {
        let resolve_target = match IpAddr::from_str(&host) {
            Ok(IpAddr::V6(_)) => format!("[{host}]:{port}"),
            _ => format!("{host}:{port}"),
        };
        let dns_timeout = (std::time::Duration::from_millis(limits.timeout_ms / 2)
            .max(std::time::Duration::from_millis(1500)))
        .min(std::time::Duration::from_millis(limits.timeout_ms));
        let resolved = tokio::time::timeout(
            dns_timeout,
            tokio::task::spawn_blocking(move || {
                resolve_target
                    .to_socket_addrs()
                    .map(|it| it.collect::<Vec<_>>())
            }),
        )
        .await
        .map_err(|_| FetchError::NetworkError(format!("DNS resolution timed out for {host}")))?
        .map_err(|e| FetchError::NetworkError(format!("DNS resolution task panicked: {e}")))?;

        let addrs = resolved.map_err(|e| {
            FetchError::NetworkError(format!("DNS resolution failed for {host}: {e}"))
        })?;

        if addrs.is_empty() {
            return Err(FetchError::NetworkError(format!(
                "DNS resolution returned no addresses for {host}"
            )));
        }
        addrs
    };

    for addr in &addrs {
        if is_blocked_address(*addr, limits) {
            return Err(FetchError::PrivateNetworkBlocked(format!(
                "DNS resolved {host} to blocked address {addr}"
            )));
        }
    }

    Ok(Some(addrs))
}

fn is_blocked_address(addr: SocketAddr, limits: &FetchLimits) -> bool {
    let class = classify_ip(addr.ip());
    !is_allowed_by_policy(class, limits.allow_localhost, limits.allow_private_network)
}

fn localhost_loopback_addrs(host: &str, port: u16) -> Option<Vec<SocketAddr>> {
    let host = normalize_hostname(host);
    if host == "localhost" || host.ends_with(".localhost") {
        Some(vec![
            SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port),
            SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), port),
        ])
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HostBlock {
    Reserved,
    Private,
}

pub(crate) fn normalize_hostname(host: &str) -> String {
    let lower = host.to_lowercase();
    let stripped = lower
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(&lower);
    stripped.strip_suffix('.').unwrap_or(stripped).to_string()
}

pub(crate) fn blocked_hostname(host: &str) -> Option<HostBlock> {
    let host = normalize_hostname(host);
    if is_reserved_hostname(&host) {
        Some(HostBlock::Reserved)
    } else if is_private_hostname(&host) {
        Some(HostBlock::Private)
    } else {
        None
    }
}

fn hostname_block_error(host: &str, allow_private_network: bool) -> Option<FetchError> {
    if allow_private_network {
        return None;
    }

    let host = normalize_hostname(host);
    match blocked_hostname(&host) {
        Some(HostBlock::Reserved) => Some(FetchError::PrivateNetworkBlocked(format!(
            "reserved hostname can never resolve: {host}"
        ))),
        Some(HostBlock::Private) => Some(FetchError::PrivateNetworkBlocked(format!(
            "private network access is disabled: {host}"
        ))),
        None => None,
    }
}

fn is_reserved_hostname(host: &str) -> bool {
    host.ends_with(".invalid") || host.ends_with(".test") || host.ends_with(".localhost")
}

fn is_private_hostname(host: &str) -> bool {
    if host == "host-gateway"
        || host == "host.docker.internal"
        || host == "metadata.google.internal"
        || host == "metadata.google"
    {
        return true;
    }
    host.ends_with(".internal")
        || host.ends_with(".private")
        || host.ends_with(".local")
        || host.ends_with(".corp")
        || host.ends_with(".lan")
        || host.ends_with(".home")
        || host.ends_with(".home.arpa")
}

fn ipv4_mapped_from_v6(v6: Ipv6Addr) -> Option<Ipv4Addr> {
    let s = v6.segments();
    if s[0] == 0 && s[1] == 0 && s[2] == 0 && s[3] == 0 && s[4] == 0 && s[5] == 0xffff {
        let octets = v6.octets();
        Some(Ipv4Addr::new(
            octets[12], octets[13], octets[14], octets[15],
        ))
    } else {
        None
    }
}

fn ipv4_compatible_from_v6(v6: Ipv6Addr) -> Option<Ipv4Addr> {
    let s = v6.segments();
    if s[0] == 0
        && s[1] == 0
        && s[2] == 0
        && s[3] == 0
        && s[4] == 0
        && s[5] == 0
        && (s[6] != 0 || s[7] != 0)
    {
        let octets = v6.octets();
        Some(Ipv4Addr::new(
            octets[12], octets[13], octets[14], octets[15],
        ))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_url_rejects_empty() {
        let limits = FetchLimits::default();
        let result = validate_url("", &limits);
        assert!(result.is_err());
    }

    #[test]
    fn validate_url_rejects_non_http() {
        let limits = FetchLimits::default();
        assert!(validate_url("file:///etc/passwd", &limits).is_err());
        assert!(validate_url("ftp://example.com", &limits).is_err());
    }

    #[test]
    fn validate_url_rejects_localhost_by_default() {
        let limits = FetchLimits::default();
        assert!(validate_url("http://localhost:8080", &limits).is_err());
        assert!(validate_url("http://127.0.0.1:8080", &limits).is_err());
    }

    #[test]
    fn validate_url_accepts_localhost_when_allowed() {
        let limits = FetchLimits {
            allow_localhost: true,
            ..Default::default()
        };
        assert!(validate_url("http://localhost:8080", &limits).is_ok());
    }

    #[test]
    fn validate_url_rejects_private_network_by_default() {
        let limits = FetchLimits::default();
        assert!(validate_url("http://192.168.1.1/", &limits).is_err());
        assert!(validate_url("http://10.0.0.1/", &limits).is_err());
    }

    #[test]
    fn validate_url_distinguishes_reserved_and_private_hostnames() {
        let limits = FetchLimits::default();
        for (url, expected) in [
            (
                "http://never-resolves.invalid/",
                "reserved hostname can never resolve: never-resolves.invalid",
            ),
            (
                "http://never-resolves.test/",
                "reserved hostname can never resolve: never-resolves.test",
            ),
            (
                "http://never-resolves.localhost/",
                "reserved hostname can never resolve: never-resolves.localhost",
            ),
            (
                "http://service.internal/",
                "private network access is disabled: service.internal",
            ),
            (
                "http://service.local/",
                "private network access is disabled: service.local",
            ),
            (
                "http://host-gateway/",
                "private network access is disabled: host-gateway",
            ),
            (
                "http://metadata.google/",
                "private network access is disabled: metadata.google",
            ),
            (
                "http://localhost/",
                "localhost access is disabled: localhost",
            ),
            (
                "http://127.0.0.1/",
                "address not allowed by policy: 127.0.0.1",
            ),
        ] {
            match validate_url(url, &limits) {
                Err(FetchError::PrivateNetworkBlocked(message)) => {
                    assert_eq!(message, expected, "unexpected message for {url}");
                }
                other => panic!("expected a private-network rejection for {url}, got {other:?}"),
            }
        }

        let allow_private = FetchLimits {
            allow_private_network: true,
            ..Default::default()
        };
        assert!(validate_url("http://never-resolves.invalid/", &allow_private).is_ok());
    }

    fn hostname_block_message<T: std::fmt::Debug>(result: Result<T, FetchError>) -> String {
        match result {
            Err(FetchError::PrivateNetworkBlocked(message)) => message,
            other => panic!("expected a private-network rejection, got {other:?}"),
        }
    }

    fn hostname_spellings(host: &str) -> [String; 4] {
        [
            host.to_string(),
            format!("{host}."),
            host.to_uppercase(),
            format!("{}.", host.to_uppercase()),
        ]
    }

    #[test]
    fn validate_url_classifies_hostname_spellings_identically() {
        let limits = FetchLimits::default();
        for (host, expected) in [
            (
                "foo.invalid",
                "reserved hostname can never resolve: foo.invalid",
            ),
            ("foo.test", "reserved hostname can never resolve: foo.test"),
            (
                "foo.localhost",
                "reserved hostname can never resolve: foo.localhost",
            ),
            (
                "service.internal",
                "private network access is disabled: service.internal",
            ),
            (
                "service.local",
                "private network access is disabled: service.local",
            ),
            (
                "service.corp",
                "private network access is disabled: service.corp",
            ),
            ("localhost", "localhost access is disabled: localhost"),
            (
                "host-gateway",
                "private network access is disabled: host-gateway",
            ),
        ] {
            for spelling in hostname_spellings(host) {
                let url = format!("http://{spelling}/");
                assert_eq!(
                    hostname_block_message(validate_url(&url, &limits)),
                    expected,
                    "unexpected message for {url}"
                );
            }
        }
    }

    #[test]
    fn validate_url_rejects_embedded_credentials() {
        let limits = FetchLimits::default();
        let result = validate_url("http://user:pass@example.com/", &limits);
        assert!(matches!(
            result,
            Err(FetchError::EmbeddedCredentialsBlocked(_))
        ));
    }

    #[test]
    fn validate_url_rejects_ipv6_zone_id_loopback() {
        let limits = FetchLimits::default();
        let result = validate_url("http://[::1%25en0]:8080/", &limits);
        assert!(
            matches!(
                result,
                Err(FetchError::PrivateNetworkBlocked(_)) | Err(FetchError::InvalidUrl(_))
            ),
            "zone-ID loopback URL must be rejected (either as blocked or invalid URL), got: {result:?}"
        );
    }

    #[test]
    fn validate_url_accepts_valid_https() {
        let limits = FetchLimits::default();
        assert!(validate_url("https://example.com/path?query=1", &limits).is_ok());
    }

    #[test]
    fn validate_url_does_not_treat_public_hostname_prefixes_as_private_ips() {
        let limits = FetchLimits::default();
        assert!(validate_url("https://10.example.com/", &limits).is_ok());
        assert!(validate_url("https://192.168.example.com/", &limits).is_ok());
        assert!(validate_url("https://slack.lan.example.com/", &limits).is_ok());
    }

    #[tokio::test]
    async fn validate_fetch_target_allows_when_fully_open() {
        let limits = FetchLimits {
            allow_private_network: true,
            allow_localhost: true,
            ..Default::default()
        };
        let url = Url::parse("http://127.0.0.1/").unwrap();
        validate_fetch_target(&url, &limits).await.unwrap();
    }

    #[tokio::test]
    async fn validate_fetch_target_rejects_loopback_literal() {
        let limits = FetchLimits::default();
        let url = Url::parse("http://127.0.0.1:8080/").unwrap();
        let result = validate_fetch_target(&url, &limits).await;
        assert!(
            matches!(result, Err(FetchError::PrivateNetworkBlocked(_))),
            "expected private network block, got: {result:?}"
        );
    }

    #[tokio::test]
    async fn validate_fetch_target_rejects_link_local_v4() {
        let limits = FetchLimits::default();
        let url = Url::parse("http://169.254.169.254/").unwrap();
        let result = validate_fetch_target(&url, &limits).await;
        assert!(
            matches!(result, Err(FetchError::PrivateNetworkBlocked(_))),
            "expected link-local block, got: {result:?}"
        );
    }

    #[tokio::test]
    async fn validate_fetch_target_distinguishes_reserved_and_private_hostnames_before_dns() {
        let limits = FetchLimits::default();
        for (url, expected) in [
            (
                "http://never-resolves.invalid/",
                "reserved hostname can never resolve: never-resolves.invalid",
            ),
            (
                "http://never-resolves.test/",
                "reserved hostname can never resolve: never-resolves.test",
            ),
            (
                "http://never-resolves.localhost/",
                "reserved hostname can never resolve: never-resolves.localhost",
            ),
            (
                "http://service.internal/",
                "private network access is disabled: service.internal",
            ),
            (
                "http://service.local/",
                "private network access is disabled: service.local",
            ),
            (
                "http://host-gateway/",
                "private network access is disabled: host-gateway",
            ),
            (
                "http://metadata.google/",
                "private network access is disabled: metadata.google",
            ),
            (
                "http://localhost/",
                "localhost access is disabled: localhost",
            ),
            (
                "http://127.0.0.1/",
                "address not allowed by policy: 127.0.0.1",
            ),
        ] {
            let url = Url::parse(url).unwrap();
            match validate_fetch_target_with_resolved_addrs(&url, &limits).await {
                Err(FetchError::PrivateNetworkBlocked(message)) => {
                    assert_eq!(message, expected, "unexpected message for {url}");
                }
                other => {
                    panic!("expected a pre-DNS private-network rejection for {url}, got {other:?}")
                }
            }
        }
    }

    #[tokio::test]
    async fn validate_fetch_target_classifies_hostname_spellings_identically() {
        let limits = FetchLimits::default();
        for (host, expected) in [
            (
                "foo.invalid",
                "reserved hostname can never resolve: foo.invalid",
            ),
            ("foo.test", "reserved hostname can never resolve: foo.test"),
            (
                "foo.localhost",
                "reserved hostname can never resolve: foo.localhost",
            ),
            (
                "service.internal",
                "private network access is disabled: service.internal",
            ),
            (
                "service.local",
                "private network access is disabled: service.local",
            ),
            (
                "service.corp",
                "private network access is disabled: service.corp",
            ),
            ("localhost", "localhost access is disabled: localhost"),
            (
                "host-gateway",
                "private network access is disabled: host-gateway",
            ),
        ] {
            for spelling in hostname_spellings(host) {
                let url = Url::parse(&format!("http://{spelling}/")).unwrap();
                let result = validate_fetch_target_with_resolved_addrs(&url, &limits).await;
                assert_eq!(
                    hostname_block_message(result),
                    expected,
                    "unexpected message for {url}"
                );
            }
        }
    }

    #[tokio::test]
    async fn validate_fetch_target_rejects_embedded_credentials() {
        let limits = FetchLimits::default();
        let url = Url::parse("http://user:pass@example.com/").unwrap();
        let result = validate_fetch_target(&url, &limits).await;
        assert!(
            matches!(result, Err(FetchError::EmbeddedCredentialsBlocked(_))),
            "expected embedded credentials block, got: {result:?}"
        );
    }

    #[tokio::test]
    async fn validate_fetch_target_allows_embedded_credentials_when_no_password() {
        let limits = FetchLimits::default();
        let url = Url::parse("http://user@example.com/").unwrap();
        let result = validate_fetch_target(&url, &limits).await;
        assert!(
            matches!(result, Err(FetchError::EmbeddedCredentialsBlocked(_))),
            "expected embedded credentials block, got: {result:?}"
        );
    }

    #[tokio::test]
    async fn validate_fetch_target_handles_v6_ula_block() {
        let limits = FetchLimits::default();
        let ula: SocketAddr = "[fc00::1]:80".parse().unwrap();
        assert!(is_blocked_address(ula, &limits));
    }

    #[tokio::test]
    async fn validate_fetch_target_handles_v6_link_local_block() {
        let limits = FetchLimits::default();
        let ll: SocketAddr = "[fe80::1]:80".parse().unwrap();
        assert!(is_blocked_address(ll, &limits));
    }

    #[tokio::test]
    async fn validate_fetch_target_handles_v4_mapped_v6_block() {
        let limits = FetchLimits::default();
        let mapped: SocketAddr = "[::ffff:10.0.0.1]:80".parse().unwrap();
        assert!(is_blocked_address(mapped, &limits));
    }

    #[tokio::test]
    async fn validate_fetch_target_handles_v4_compatible_v6_block() {
        let limits = FetchLimits::default();
        let compat: SocketAddr = "[::10.0.0.1]:80".parse().unwrap();
        assert!(is_blocked_address(compat, &limits));
    }

    #[tokio::test]
    async fn validate_fetch_target_resolves_ipv6_literal_with_port() {
        let limits = FetchLimits {
            allow_localhost: true,
            ..Default::default()
        };
        let url = Url::parse("http://[::1]:8080/").unwrap();
        let result = validate_fetch_target_with_resolved_addrs(&url, &limits).await;
        assert!(result.is_ok(), "IPv6 literal resolution failed: {result:?}");
        assert_eq!(
            result.unwrap().unwrap(),
            vec!["[::1]:8080".parse().unwrap()]
        );
    }

    #[tokio::test]
    async fn validate_fetch_target_resolves_localhost_names_to_loopback() {
        let limits = FetchLimits {
            allow_private_network: true,
            allow_localhost: true,
            ..Default::default()
        };
        for url in [
            "http://localhost:8080/",
            "http://localhost.:8080/",
            "http://www.localhost:8080/",
            "http://SUB.WWW.LOCALHOST.:8080/",
        ] {
            let url = Url::parse(url).unwrap();
            let addrs = validate_fetch_target_with_resolved_addrs(&url, &limits)
                .await
                .unwrap_or_else(|error| panic!("resolution failed for {url}: {error:?}"))
                .expect("resolved addresses");
            assert_eq!(
                addrs,
                vec![
                    "127.0.0.1:8080".parse::<SocketAddr>().unwrap(),
                    "[::1]:8080".parse::<SocketAddr>().unwrap(),
                ],
                "unexpected addresses for {url}"
            );
        }
    }

    #[tokio::test]
    async fn validate_fetch_target_requires_localhost_permission_for_localhost_names() {
        let limits = FetchLimits {
            allow_private_network: true,
            allow_localhost: false,
            ..Default::default()
        };
        for url in ["http://localhost/", "http://www.localhost/"] {
            let url = Url::parse(url).unwrap();
            let result = validate_fetch_target_with_resolved_addrs(&url, &limits).await;
            assert!(
                matches!(result, Err(FetchError::PrivateNetworkBlocked(_))),
                "expected localhost block for {url}, got {result:?}"
            );
        }
    }

    #[test]
    fn ipv4_mapped_from_v6_parses_known_form() {
        let v6: Ipv6Addr = "::ffff:10.0.0.1".parse().unwrap();
        let v4 = ipv4_mapped_from_v6(v6).expect("expected mapped v4");
        assert_eq!(v4, Ipv4Addr::new(10, 0, 0, 1));
    }

    #[test]
    fn ipv4_mapped_from_v6_rejects_unmapped() {
        let v6: Ipv6Addr = "2001:db8::1".parse().unwrap();
        assert!(ipv4_mapped_from_v6(v6).is_none());
    }

    #[test]
    fn classify_ip_loopback_v4() {
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))),
            AddressClass::Loopback
        );
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(127, 255, 255, 255))),
            AddressClass::Loopback
        );
    }

    #[test]
    fn classify_ip_loopback_v6() {
        assert_eq!(
            classify_ip(IpAddr::V6("::1".parse().unwrap())),
            AddressClass::Loopback
        );
    }

    #[test]
    fn classify_ip_private_v4() {
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1))),
            AddressClass::Private
        );
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(172, 16, 0, 1))),
            AddressClass::Private
        );
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1))),
            AddressClass::Private
        );
    }

    #[test]
    fn classify_ip_link_local_v4() {
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(169, 254, 0, 1))),
            AddressClass::LinkLocal
        );
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254))),
            AddressClass::LinkLocal
        );
    }

    #[test]
    fn classify_ip_cgnat() {
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(100, 64, 0, 1))),
            AddressClass::CarrierGradeNat
        );
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(100, 127, 255, 255))),
            AddressClass::CarrierGradeNat
        );
    }

    #[test]
    fn classify_ip_documentation_v4() {
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1))),
            AddressClass::Documentation
        );
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(198, 51, 100, 1))),
            AddressClass::Documentation
        );
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 1))),
            AddressClass::Documentation
        );
    }

    #[test]
    fn classify_ip_public_v4() {
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))),
            AddressClass::Public
        );
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1))),
            AddressClass::Public
        );
    }

    #[test]
    fn classify_ip_multicast_v4() {
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(224, 0, 0, 1))),
            AddressClass::Multicast
        );
    }

    #[test]
    fn classify_ip_v6_ula() {
        assert_eq!(
            classify_ip(IpAddr::V6("fc00::1".parse().unwrap())),
            AddressClass::Private
        );
        assert_eq!(
            classify_ip(IpAddr::V6("fd00::1".parse().unwrap())),
            AddressClass::Private
        );
    }

    #[test]
    fn classify_ipv6_site_local_and_nat64_prefixes() {
        assert_eq!(
            classify_ip(IpAddr::V6("fec0::1".parse().unwrap())),
            AddressClass::Private
        );
        assert_eq!(
            classify_ip(IpAddr::V6("feff::1".parse().unwrap())),
            AddressClass::Private
        );
        assert_eq!(
            classify_ip(IpAddr::V6("64:ff9b:1::1".parse().unwrap())),
            AddressClass::Private
        );
        assert_eq!(
            classify_ip(IpAddr::V6("64:ff9b::10.0.0.1".parse().unwrap())),
            AddressClass::Private
        );
        assert_eq!(
            classify_ip(IpAddr::V6("64:ff9b::192.168.1.1".parse().unwrap())),
            AddressClass::Private
        );
        assert_eq!(
            classify_ip(IpAddr::V6("64:ff9b::127.0.0.1".parse().unwrap())),
            AddressClass::Loopback
        );
        assert_eq!(
            classify_ip(IpAddr::V6("64:ff9b::8.8.8.8".parse().unwrap())),
            AddressClass::Public
        );
    }

    #[test]
    fn classify_ip_v4_compatible_v6_uses_embedded_v4() {
        assert_eq!(
            classify_ip(IpAddr::V6("::10.0.0.1".parse().unwrap())),
            AddressClass::Private
        );
        assert_eq!(
            classify_ip(IpAddr::V6("::93.184.216.34".parse().unwrap())),
            AddressClass::Public
        );
    }

    #[test]
    fn classify_ip_v6_link_local() {
        assert_eq!(
            classify_ip(IpAddr::V6("fe80::1".parse().unwrap())),
            AddressClass::LinkLocal
        );
    }

    #[test]
    fn classify_ip_v6_documentation() {
        assert_eq!(
            classify_ip(IpAddr::V6("2001:db8::1".parse().unwrap())),
            AddressClass::Documentation
        );
    }

    #[test]
    fn classify_ip_v6_multicast() {
        assert_eq!(
            classify_ip(IpAddr::V6("ff02::1".parse().unwrap())),
            AddressClass::Multicast
        );
    }

    #[test]
    fn classify_ip_v6_public() {
        assert_eq!(
            classify_ip(IpAddr::V6("2607:f8b0:4004:800::200e".parse().unwrap())),
            AddressClass::Public
        );
    }

    #[test]
    fn classify_ip_v4_mapped_v6() {
        let v6: Ipv6Addr = "::ffff:10.0.0.1".parse().unwrap();
        assert_eq!(classify_ip(IpAddr::V6(v6)), AddressClass::Private);
    }

    #[test]
    fn classify_ip_reserved_v4() {
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::UNSPECIFIED)),
            AddressClass::Reserved
        );
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0))),
            AddressClass::Reserved
        );
        assert_eq!(
            classify_ip(IpAddr::V4(Ipv4Addr::new(192, 0, 0, 1))),
            AddressClass::Reserved
        );
    }

    #[test]
    fn is_allowed_by_policy_public_always_allowed() {
        assert!(is_allowed_by_policy(AddressClass::Public, false, false));
        assert!(is_allowed_by_policy(AddressClass::Public, true, true));
    }

    #[test]
    fn is_allowed_by_policy_loopback_only_by_localhost_flag() {
        assert!(is_allowed_by_policy(AddressClass::Loopback, true, false));
        assert!(!is_allowed_by_policy(AddressClass::Loopback, false, false));
        assert!(is_allowed_by_policy(AddressClass::Loopback, true, true));
        assert!(!is_allowed_by_policy(AddressClass::Loopback, false, true));
    }

    #[test]
    fn is_allowed_by_policy_private_only_by_private_network_flag() {
        assert!(is_allowed_by_policy(AddressClass::Private, false, true));
        assert!(!is_allowed_by_policy(AddressClass::Private, false, false));
        assert!(is_allowed_by_policy(AddressClass::Private, true, true));
        assert!(!is_allowed_by_policy(AddressClass::Private, true, false));
    }

    #[test]
    fn validate_url_loopback_all_four_combinations() {
        let url = "http://127.0.0.1:8080/";

        let r00 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(
            r00.is_err(),
            "localhost=false,private=false should block loopback"
        );

        let r01 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(
            r01.is_err(),
            "localhost=false,private=true should still block loopback"
        );

        let r10 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(
            r10.is_ok(),
            "localhost=true,private=false should allow loopback"
        );

        let r11 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(
            r11.is_ok(),
            "localhost=true,private=true should allow loopback"
        );
    }

    #[test]
    fn validate_url_private_all_four_combinations() {
        let url = "http://10.0.0.1:8080/";

        let r00 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(
            r00.is_err(),
            "localhost=false,private=false should block private"
        );

        let r01 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(
            r01.is_ok(),
            "localhost=false,private=true should allow private"
        );

        let r10 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(
            r10.is_err(),
            "localhost=true,private=false should block private"
        );

        let r11 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(
            r11.is_ok(),
            "localhost=true,private=true should allow private"
        );
    }

    #[test]
    fn validate_url_192_168_all_four_combinations() {
        let url = "http://192.168.1.1:8080/";

        let r00 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(r00.is_err());

        let r01 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(r01.is_ok());

        let r10 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(r10.is_err());

        let r11 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(r11.is_ok());
    }

    #[test]
    fn validate_url_link_local_all_four_combinations() {
        let url = "http://169.254.169.254:80/";

        let r00 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(r00.is_err());

        let r01 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(r01.is_ok());

        let r10 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(r10.is_err());

        let r11 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(r11.is_ok());
    }

    #[test]
    fn validate_url_public_always_allowed() {
        let url = "http://8.8.8.8:80/";

        let r00 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(r00.is_ok(), "public IP should always be allowed");

        let r11 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(r11.is_ok(), "public IP should always be allowed");
    }

    #[test]
    fn validate_url_v6_loopback_all_four_combinations() {
        let url = "http://[::1]:8080/";

        let r00 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(r00.is_err());

        let r01 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: false,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(r01.is_err());

        let r10 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: false,
                ..Default::default()
            },
        );
        assert!(r10.is_ok());

        let r11 = validate_url(
            url,
            &FetchLimits {
                allow_localhost: true,
                allow_private_network: true,
                ..Default::default()
            },
        );
        assert!(r11.is_ok());
    }

    #[test]
    fn is_blocked_address_all_four_combinations() {
        let loopback: SocketAddr = "127.0.0.1:80".parse().unwrap();
        let private: SocketAddr = "10.0.0.1:80".parse().unwrap();
        let link_local: SocketAddr = "169.254.169.254:80".parse().unwrap();
        let public: SocketAddr = "8.8.8.8:80".parse().unwrap();

        let r00 = FetchLimits {
            allow_localhost: false,
            allow_private_network: false,
            ..Default::default()
        };
        assert!(is_blocked_address(loopback, &r00));
        assert!(is_blocked_address(private, &r00));
        assert!(is_blocked_address(link_local, &r00));
        assert!(!is_blocked_address(public, &r00));

        let r01 = FetchLimits {
            allow_localhost: false,
            allow_private_network: true,
            ..Default::default()
        };
        assert!(is_blocked_address(loopback, &r01));
        assert!(!is_blocked_address(private, &r01));
        assert!(!is_blocked_address(link_local, &r01));
        assert!(!is_blocked_address(public, &r01));

        let r10 = FetchLimits {
            allow_localhost: true,
            allow_private_network: false,
            ..Default::default()
        };
        assert!(!is_blocked_address(loopback, &r10));
        assert!(is_blocked_address(private, &r10));
        assert!(is_blocked_address(link_local, &r10));
        assert!(!is_blocked_address(public, &r10));

        let r11 = FetchLimits {
            allow_localhost: true,
            allow_private_network: true,
            ..Default::default()
        };
        assert!(!is_blocked_address(loopback, &r11));
        assert!(!is_blocked_address(private, &r11));
        assert!(!is_blocked_address(link_local, &r11));
        assert!(!is_blocked_address(public, &r11));
    }

    #[test]
    fn is_blocked_address_v6_all_four_combinations() {
        let loopback: SocketAddr = "[::1]:80".parse().unwrap();
        let ula: SocketAddr = "[fc00::1]:80".parse().unwrap();
        let link_local: SocketAddr = "[fe80::1]:80".parse().unwrap();
        let public: SocketAddr = "[2607:f8b0:4004:800::200e]:80".parse().unwrap();

        let r00 = FetchLimits {
            allow_localhost: false,
            allow_private_network: false,
            ..Default::default()
        };
        assert!(is_blocked_address(loopback, &r00));
        assert!(is_blocked_address(ula, &r00));
        assert!(is_blocked_address(link_local, &r00));
        assert!(!is_blocked_address(public, &r00));

        let r01 = FetchLimits {
            allow_localhost: false,
            allow_private_network: true,
            ..Default::default()
        };
        assert!(is_blocked_address(loopback, &r01));
        assert!(!is_blocked_address(ula, &r01));
        assert!(!is_blocked_address(link_local, &r01));
        assert!(!is_blocked_address(public, &r01));

        let r10 = FetchLimits {
            allow_localhost: true,
            allow_private_network: false,
            ..Default::default()
        };
        assert!(!is_blocked_address(loopback, &r10));
        assert!(is_blocked_address(ula, &r10));
        assert!(is_blocked_address(link_local, &r10));
        assert!(!is_blocked_address(public, &r10));

        let r11 = FetchLimits {
            allow_localhost: true,
            allow_private_network: true,
            ..Default::default()
        };
        assert!(!is_blocked_address(loopback, &r11));
        assert!(!is_blocked_address(ula, &r11));
        assert!(!is_blocked_address(link_local, &r11));
        assert!(!is_blocked_address(public, &r11));
    }

    #[test]
    fn is_blocked_address_v4_mapped_v6_private() {
        let mapped: SocketAddr = "[::ffff:10.0.0.1]:80".parse().unwrap();
        let r00 = FetchLimits {
            allow_localhost: false,
            allow_private_network: false,
            ..Default::default()
        };
        assert!(is_blocked_address(mapped, &r00));

        let r01 = FetchLimits {
            allow_localhost: false,
            allow_private_network: true,
            ..Default::default()
        };
        assert!(!is_blocked_address(mapped, &r01));
    }
}
