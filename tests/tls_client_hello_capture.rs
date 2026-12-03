#![cfg(feature = "live-smoke")]

//! Loopback ClientHello capture.
//!
//! Evidence only: it records what eggsearch's TLS stack actually offers, so a transport claim
//! has a retained capture behind it. It is opt-in, loopback only, and never part of a gate.
//!
//! Run with `cargo test --locked --features live-smoke --test tls_client_hello_capture -- --ignored
//! --nocapture`, with `EGGSEARCH_TLS_CAPTURE_PATH` naming an output path outside the repository.

use std::io::Read;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

use eggsearch::core::fetch::ExtractMode;
use eggsearch::fetch::client::FetchClient;
use eggsearch::fetch::limits::FetchLimits;

/// Environment variable naming the capture output path.
const CAPTURE_ENV: &str = "EGGSEARCH_TLS_CAPTURE_PATH";

/// TLS handshake content type.
const CONTENT_TYPE_HANDSHAKE: u8 = 0x16;

/// Handshake message type for a client hello.
const HANDSHAKE_CLIENT_HELLO: u8 = 0x01;

/// Extension type for the ALPN protocol list.
const EXTENSION_ALPN: u16 = 16;

/// Extension type for the supported groups list.
const EXTENSION_SUPPORTED_GROUPS: u16 = 10;

/// The X25519MLKEM768 key-exchange group.
const GROUP_X25519MLKEM768: u16 = 4588;

/// The SECP256R1MLKEM768 key-exchange group.
const GROUP_SECP256R1MLKEM768: u16 = 4587;

/// The draft X25519Kyber768Draft00 key-exchange group.
const GROUP_X25519KYBER768DRAFT00: u16 = 0x6399;

/// What one captured ClientHello offers.
#[derive(Clone, Debug, Default)]
struct ClientHello {
    alpn: Vec<String>,
    groups: Vec<u16>,
    cipher_suites: Vec<u16>,
    grease: bool,
    post_quantum: bool,
}

#[tokio::test]
#[ignore]
async fn tls_client_hello_capture_records_the_offered_identity() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback listener binds");
    let port = listener
        .local_addr()
        .expect("the listener has an address")
        .port();
    let (sender, receiver) = mpsc::channel();

    let capture = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the client connects");
        let mut bytes = Vec::new();
        let mut stream = stream;
        let _ = stream.read_to_end(&mut bytes);
        let _ = sender.send(bytes);
    });

    let mut limits = FetchLimits {
        allow_localhost: true,
        allow_private_network: true,
        timeout_ms: 5_000,
        ..FetchLimits::default()
    };
    limits.timeout_ms = 5_000;
    let client = FetchClient::new(limits, "eggsearch/tls-capture".to_string(), false)
        .expect("the client builds");
    let _ = client
        .fetch(
            &format!("https://127.0.0.1:{port}/"),
            None,
            ExtractMode::Text,
            false,
            None,
        )
        .await;

    let bytes = receiver
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the client sends a ClientHello");
    capture.join().expect("the capture thread ends");

    let hello = parse_client_hello(&bytes).unwrap_or_else(|| {
        panic!(
            "the ClientHello parses: {} bytes captured, prefix {:02x?}",
            bytes.len(),
            &bytes[..bytes.len().min(16)]
        )
    });
    assert!(
        !hello.alpn.is_empty(),
        "the capture must record an ALPN list"
    );
    assert!(
        !hello.groups.is_empty(),
        "the capture must record a supported-group list"
    );
    assert!(
        !hello.cipher_suites.is_empty(),
        "the capture must record a cipher-suite list"
    );

    println!(
        "alpn={:?} groups={:?} ciphers={} grease={} post_quantum={}",
        hello.alpn,
        hello.groups,
        hello.cipher_suites.len(),
        hello.grease,
        hello.post_quantum
    );

    if let Some(path) = std::env::var_os(CAPTURE_ENV) {
        let path = PathBuf::from(path);
        if !path.as_os_str().is_empty() {
            let path = refuse_repository_path(&path);
            let report = serde_json::json!({
                "capture": "tls_client_hello",
                "version": env!("CARGO_PKG_VERSION"),
                "date_utc": chrono::Utc::now().format("%Y-%m-%d").to_string(),
                "alpn": hello.alpn,
                "groups": hello.groups,
                "cipher_suites": hello.cipher_suites,
                "grease": hello.grease,
                "post_quantum": hello.post_quantum,
            });
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).expect("the capture directory is created");
            }
            std::fs::write(
                &path,
                serde_json::to_vec_pretty(&report).expect("the bundle encodes"),
            )
            .expect("the capture is written");
            println!("capture written to {}", path.display());
        }
    }
}

fn parse_client_hello(bytes: &[u8]) -> Option<ClientHello> {
    if bytes.len() < 6 || bytes[0] != CONTENT_TYPE_HANDSHAKE {
        return None;
    }
    let record_len = u16::from_be_bytes([bytes[3], bytes[4]]) as usize;
    let body = bytes.get(5..5 + record_len.min(bytes.len().saturating_sub(5)))?;
    if body.first()? != &HANDSHAKE_CLIENT_HELLO {
        return None;
    }
    let hello = body.get(4..)?;
    let _legacy_version = hello.get(0..2)?;
    let _random = hello.get(2..34)?;
    let session_len = *hello.get(34)? as usize;
    let mut cursor = 35 + session_len;
    let cipher_len = u16::from_be_bytes([*hello.get(cursor)?, *hello.get(cursor + 1)?]) as usize;
    cursor += 2;
    let cipher_bytes = hello.get(cursor..cursor + cipher_len)?;
    let cipher_suites = cipher_bytes
        .chunks_exact(2)
        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
        .collect::<Vec<_>>();
    cursor += cipher_len;
    let compression_len = *hello.get(cursor)? as usize;
    cursor += 1 + compression_len;
    let extensions_len =
        u16::from_be_bytes([*hello.get(cursor)?, *hello.get(cursor + 1)?]) as usize;
    cursor += 2;
    let extensions = hello.get(cursor..cursor + extensions_len)?;

    let mut hello = ClientHello {
        cipher_suites,
        ..ClientHello::default()
    };
    let mut offset = 0usize;
    while offset + 4 <= extensions.len() {
        let kind = u16::from_be_bytes([extensions[offset], extensions[offset + 1]]);
        let len = u16::from_be_bytes([extensions[offset + 2], extensions[offset + 3]]) as usize;
        let data = extensions.get(offset + 4..offset + 4 + len)?;
        match kind {
            EXTENSION_ALPN => hello.alpn = parse_alpn(data),
            EXTENSION_SUPPORTED_GROUPS => hello.groups = parse_groups(data),
            _ => {}
        }
        offset += 4 + len;
    }
    hello.grease = hello
        .groups
        .iter()
        .chain(hello.cipher_suites.iter())
        .any(|value| is_grease(*value));
    hello.post_quantum = hello.groups.iter().any(|group| {
        matches!(
            *group,
            GROUP_X25519MLKEM768 | GROUP_SECP256R1MLKEM768 | GROUP_X25519KYBER768DRAFT00
        )
    });
    Some(hello)
}

fn parse_alpn(data: &[u8]) -> Vec<String> {
    let Some(list_len) = data.get(0..2) else {
        return Vec::new();
    };
    let list_len = u16::from_be_bytes([list_len[0], list_len[1]]) as usize;
    let mut protocols = Vec::new();
    let mut offset = 2usize;
    let end = (2 + list_len).min(data.len());
    while offset < end {
        let Some(len) = data.get(offset) else {
            break;
        };
        let len = *len as usize;
        let start = offset + 1;
        let Some(value) = data.get(start..start + len) else {
            break;
        };
        protocols.push(String::from_utf8_lossy(value).into_owned());
        offset = start + len;
    }
    protocols
}

fn parse_groups(data: &[u8]) -> Vec<u16> {
    let Some(list_len) = data.get(0..2) else {
        return Vec::new();
    };
    let list_len = u16::from_be_bytes([list_len[0], list_len[1]]) as usize;
    data.get(2..2 + list_len)
        .unwrap_or_default()
        .chunks_exact(2)
        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
        .collect()
}

fn is_grease(value: u16) -> bool {
    let bytes = value.to_be_bytes();
    bytes[0] == bytes[1] && (bytes[0] & 0x0f) == 0x0a
}

/// Refuses a capture path inside the repository.
fn refuse_repository_path(path: &Path) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    if absolute
        .components()
        .collect::<PathBuf>()
        .starts_with(&root)
    {
        panic!(
            "the capture is retained outside the repository: {} is inside {}",
            path.display(),
            root.display()
        );
    }
    absolute
}
