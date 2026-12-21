use std::collections::BTreeSet;
use std::fs;

use eggsearch::{
    core::security::KevStatus, core::workflow::STABLE_TOOL_NAMES, mcp::advertisement, sdk::ToolName,
};

fn read_source(path: &str) -> String {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    fs::read_to_string(format!("{manifest_dir}/{path}"))
        .unwrap_or_else(|e| panic!("failed to read {path}: {e}"))
}

fn strip_test_code(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut in_test = false;
    for line in source.lines() {
        if line.trim_start().starts_with("#[cfg(test)]") {
            in_test = true;
        }
        if !in_test {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn strip_comments_and_strings_impl(source: &str, strip_strings: bool) -> String {
    let bytes = source.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    let n = bytes.len();
    while i < n {
        let b = bytes[i];
        if b == b'/' && i + 1 < n && bytes[i + 1] == b'/' {
            out.push(b' ');
            out.push(b' ');
            i += 2;
            while i < n && bytes[i] != b'\n' {
                out.push(b' ');
                i += 1;
            }
            continue;
        }
        if b == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
            out.push(b' ');
            out.push(b' ');
            i += 2;
            let mut depth = 1usize;
            while i < n && depth > 0 {
                if bytes[i] == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
                    out.push(b' ');
                    out.push(b' ');
                    i += 2;
                    depth += 1;
                    continue;
                }
                if bytes[i] == b'*' && i + 1 < n && bytes[i + 1] == b'/' {
                    out.push(b' ');
                    out.push(b' ');
                    i += 2;
                    depth -= 1;
                    continue;
                }
                if bytes[i] == b'\n' {
                    out.push(b'\n');
                } else {
                    out.push(b' ');
                }
                i += 1;
            }
            continue;
        }
        if b == b'r' {
            let mut j = i + 1;
            while j < n && bytes[j] == b'#' {
                j += 1;
            }
            if j < n && bytes[j] == b'"' {
                let hashes = j - (i + 1);
                out.push(b' ');
                out.extend(std::iter::repeat_n(b' ', hashes));
                out.push(b' ');
                i = j + 1;
                loop {
                    if i >= n {
                        break;
                    }
                    if bytes[i] == b'"' {
                        let mut k = i + 1;
                        let mut ok = true;
                        for _ in 0..hashes {
                            if k >= n || bytes[k] != b'#' {
                                ok = false;
                                break;
                            }
                            k += 1;
                        }
                        if ok {
                            if strip_strings {
                                out.push(b' ');
                                out.extend(std::iter::repeat_n(b' ', hashes));
                                out.push(b' ');
                            } else {
                                out.push(b'"');
                                out.extend(std::iter::repeat_n(b'#', hashes));
                            }
                            i = k;
                            break;
                        }
                    }
                    if bytes[i] == b'\n' {
                        out.push(b'\n');
                    } else if strip_strings {
                        out.push(b' ');
                    } else {
                        out.push(bytes[i]);
                    }
                    i += 1;
                }
                continue;
            }
        }
        if b == b'"' {
            out.push(b'"');
            i += 1;
            while i < n {
                let c = bytes[i];
                if c == b'\\' && i + 1 < n {
                    if strip_strings {
                        out.push(b' ');
                        out.push(b' ');
                    } else {
                        out.push(c);
                        out.push(bytes[i + 1]);
                    }
                    i += 2;
                    continue;
                }
                if c == b'"' {
                    out.push(b'"');
                    i += 1;
                    break;
                }
                if c == b'\n' {
                    out.push(b'\n');
                } else if strip_strings {
                    out.push(b' ');
                } else {
                    out.push(c);
                }
                i += 1;
            }
            continue;
        }
        if b == b'\'' {
            let mut is_char = false;
            if i + 2 < n && bytes[i + 1] == b'\\' {
                let mut k = i + 2;
                while k < n && bytes[k] != b'\'' && bytes[k] != b'\n' && k - (i + 2) < 8 {
                    k += 1;
                }
                if k < n && bytes[k] == b'\'' {
                    is_char = true;
                }
            } else if i + 2 < n && bytes[i + 2] == b'\'' && bytes[i + 1] != b'\n' {
                is_char = true;
            }
            if is_char {
                out.push(b'\'');
                i += 1;
                while i < n {
                    let c = bytes[i];
                    if c == b'\\' && i + 1 < n {
                        out.push(b' ');
                        out.push(b' ');
                        i += 2;
                        continue;
                    }
                    if c == b'\'' {
                        out.push(b'\'');
                        i += 1;
                        break;
                    }
                    if c == b'\n' {
                        out.push(b'\n');
                    } else {
                        out.push(b' ');
                    }
                    i += 1;
                }
                continue;
            }
            out.push(b);
            i += 1;
            continue;
        }
        out.push(b);
        i += 1;
    }
    String::from_utf8(out).expect("ascii preserving transform stays utf8")
}

fn strip_comments_keep_strings(source: &str) -> String {
    strip_comments_and_strings_impl(source, false)
}

fn strip_comments_and_strings(source: &str) -> String {
    strip_comments_and_strings_impl(source, true)
}

fn find_matching_brace(s: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = open;
    while i < s.len() {
        if s[i] == b'{' {
            depth += 1;
        } else if s[i] == b'}' {
            if depth == 0 {
                return None;
            }
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn strip_cfg_test_modules_impl(cleaned: &str) -> String {
    let mut bytes = cleaned.as_bytes().to_vec();
    let mut search_from = 0usize;
    loop {
        let hay = &bytes[search_from..];
        let hay_str = match std::str::from_utf8(hay) {
            Ok(v) => v,
            Err(_) => break,
        };
        let rel = match hay_str.find("cfg(test)") {
            Some(v) => v,
            None => break,
        };
        let attr_pos = search_from + rel;
        let mut attr_start = attr_pos;
        while attr_start > 0 && bytes[attr_start - 1] != b'\n' {
            if bytes[attr_start - 1] == b'#' {
                attr_start -= 1;
                break;
            }
            if bytes[attr_start - 1] == b'[' {
                if attr_start >= 2 && bytes[attr_start - 2] == b'#' {
                    attr_start -= 2;
                    break;
                }
                break;
            }
            attr_start -= 1;
        }
        let mut k = attr_pos + "cfg(test)".len();
        while k < bytes.len()
            && (bytes[k] == b' ' || bytes[k] == b'\t' || bytes[k] == b'\n' || bytes[k] == b'\r')
        {
            k += 1;
        }
        while k < bytes.len() && bytes[k] == b']' {
            k += 1;
        }
        while k < bytes.len()
            && (bytes[k] == b' ' || bytes[k] == b'\t' || bytes[k] == b'\n' || bytes[k] == b'\r')
        {
            k += 1;
        }
        let mut is_mod = false;
        if k + 3 <= bytes.len() && &bytes[k..k + 3] == b"mod" {
            let before_ok = k == 0 || !is_ident_char(bytes[k - 1]);
            let after_ok = k + 3 >= bytes.len() || !is_ident_char(bytes[k + 3]);
            if before_ok && after_ok {
                is_mod = true;
            }
        }
        if is_mod {
            let mut brace = k + 3;
            while brace < bytes.len() && bytes[brace] != b'{' {
                brace += 1;
            }
            if brace >= bytes.len() {
                break;
            }
            if let Some(end) = find_matching_brace(&bytes, brace) {
                for slot in &mut bytes[attr_start..=end] {
                    if *slot != b'\n' {
                        *slot = b' ';
                    }
                }
                search_from = end + 1;
                continue;
            } else {
                break;
            }
        }
        let mut is_fn = false;
        if k + 2 <= bytes.len() && &bytes[k..k + 2] == b"fn" {
            let before_ok = k == 0 || !is_ident_char(bytes[k - 1]);
            let after_ok = k + 2 >= bytes.len() || !is_ident_char(bytes[k + 2]);
            if before_ok && after_ok {
                is_fn = true;
            }
        }
        if is_fn {
            let mut brace = k + 2;
            while brace < bytes.len() && bytes[brace] != b'{' && bytes[brace] != b';' {
                brace += 1;
            }
            if brace < bytes.len() && bytes[brace] == b'{' {
                if let Some(end) = find_matching_brace(&bytes, brace) {
                    for slot in &mut bytes[attr_start..=end] {
                        if *slot != b'\n' {
                            *slot = b' ';
                        }
                    }
                    search_from = end + 1;
                    continue;
                }
            }
        }
        search_from = attr_pos + 1;
    }
    String::from_utf8(bytes).expect("ascii preserving transform stays utf8")
}

fn production_code_clean(source: &str) -> String {
    let no_comments_strings = strip_comments_and_strings(source);
    strip_cfg_test_modules_impl(&no_comments_strings)
}

fn production_code_for_shell(source: &str) -> String {
    strip_cfg_test_modules_impl(&strip_comments_keep_strings(source))
}

fn production_rust_files() -> Vec<std::path::PathBuf> {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let root = std::path::PathBuf::from(format!("{manifest}/src"));
    let mut files = Vec::new();
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).expect("src dir readable");
        let mut batch: Vec<std::path::PathBuf> = Vec::new();
        for entry in entries {
            let entry = entry.expect("dir entry readable");
            let path = entry.path();
            if let Ok(meta) = std::fs::symlink_metadata(&path) {
                if meta.file_type().is_symlink() {
                    continue;
                }
            }
            if path.is_dir() {
                batch.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
        batch.sort();
        for d in batch.into_iter().rev() {
            stack.push(d);
        }
    }
    files.sort();
    files
}

fn has_output_call(cleaned: &str) -> bool {
    let b = cleaned.as_bytes();
    let mut i = 0usize;
    while i + 7 < b.len() {
        if b[i] == b'.' && i + 7 < b.len() && &b[i..i + 7] == b".output" {
            let mut j = i + 7;
            while j < b.len() && (b[j] == b' ' || b[j] == b'\t' || b[j] == b'\n' || b[j] == b'\r') {
                j += 1;
            }
            if j < b.len() && b[j] == b'(' {
                j += 1;
                while j < b.len()
                    && (b[j] == b' ' || b[j] == b'\t' || b[j] == b'\n' || b[j] == b'\r')
                {
                    j += 1;
                }
                if j < b.len() && b[j] == b')' {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

fn has_wait_with_output(cleaned: &str) -> bool {
    cleaned.contains("wait_with_output")
}

fn has_shell_wrapper(keep_strings: &str) -> bool {
    let b = keep_strings.as_bytes();
    let needle = b"Command::new";
    let shells = [
        "sh",
        "bash",
        "dash",
        "zsh",
        "fish",
        "cmd",
        "powershell",
        "pwsh",
    ];
    let mut i = 0usize;
    while i + needle.len() <= b.len() {
        if &b[i..i + needle.len()] == needle {
            let mut j = i + needle.len();
            while j < b.len() && (b[j] == b' ' || b[j] == b'\t' || b[j] == b'\n' || b[j] == b'\r') {
                j += 1;
            }
            if j < b.len() && b[j] == b'(' {
                j += 1;
                while j < b.len()
                    && (b[j] == b' ' || b[j] == b'\t' || b[j] == b'\n' || b[j] == b'\r')
                {
                    j += 1;
                }
                if j < b.len() && b[j] == b'"' {
                    j += 1;
                    let start = j;
                    while j < b.len() && b[j] != b'"' && b[j] != b'\n' {
                        if b[j] == b'\\' && j + 1 < b.len() {
                            j += 2;
                        } else {
                            j += 1;
                        }
                    }
                    if j < b.len() && b[j] == b'"' {
                        let name = std::str::from_utf8(&b[start..j])
                            .unwrap_or("")
                            .trim()
                            .to_ascii_lowercase();
                        let base = name.trim_end_matches(".exe").to_string();
                        if shells.contains(&base.as_str()) {
                            return true;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    false
}

#[test]
fn no_unbounded_forge_body_reads() {
    let forbidden = [".text().await", ".bytes().await", ".json().await"];
    for path in [
        "src/meta/forge_adapter/mod.rs",
        "src/meta/forge_adapter/policy.rs",
        "src/meta/forge_adapter/budget.rs",
        "src/meta/forge_adapter/github.rs",
        "src/meta/forge_adapter/gitlab.rs",
        "src/meta/forge_adapter/gitea.rs",
        "src/meta/forge_adapter/urls.rs",
    ] {
        let non_test = strip_test_code(&read_source(path));
        for pattern in &forbidden {
            assert!(
                !non_test.contains(pattern),
                "{path} contains forbidden unbounded read pattern: {pattern}"
            );
        }
    }
}

#[test]
fn no_unbounded_git_output() {
    let source = read_source("src/meta/local_inventory_cache.rs");
    let non_test = strip_test_code(&source);

    assert!(
        !non_test.contains(".output()"),
        "local_inventory_cache.rs (non-test) contains unbounded .output() call; use run_bounded_command() instead"
    );
}

#[test]
fn forge_host_modules_share_policy_and_transport() {
    let forbidden = [
        "Client::builder(",
        "follow_redirects(",
        "lookup_host(",
        "IpAddr",
        "Ipv4Addr",
        "Ipv6Addr",
        "classify_ipv4_forge(",
        "classify_ipv6_forge(",
        "validate_base_url_common(",
    ];
    for path in [
        "src/meta/forge_adapter/github.rs",
        "src/meta/forge_adapter/gitlab.rs",
        "src/meta/forge_adapter/gitea.rs",
    ] {
        let source = strip_test_code(&read_source(path));
        for pattern in forbidden {
            assert!(
                !source.contains(pattern),
                "{path} must use shared forge policy and transport; found {pattern}"
            );
        }
    }
}

#[test]
fn captured_production_processes_use_the_bounded_runner() {
    let files = production_rust_files();
    assert!(
        !files.is_empty(),
        "production file walk must find src files"
    );
    let mut checked = 0usize;
    for path in files {
        let rel = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .expect("under manifest")
            .to_string_lossy()
            .trim_start_matches('/')
            .to_string();
        let source = std::fs::read_to_string(&path).expect("readable");
        let cleaned = production_code_clean(&source);
        assert!(
            !has_output_call(&cleaned),
            "{rel} contains a raw captured process output path"
        );
        assert!(
            !has_wait_with_output(&cleaned),
            "{rel} contains wait_with_output"
        );
        checked += 1;
    }
    assert!(
        checked > 50,
        "walk must cover the production tree, got {checked}"
    );
}

#[test]
fn shell_wrappers_rejected_in_production() {
    let files = production_rust_files();
    for path in files {
        let rel = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .expect("under manifest")
            .to_string_lossy()
            .trim_start_matches('/')
            .to_string();
        let source = std::fs::read_to_string(&path).expect("readable");
        let keep = production_code_for_shell(&source);
        assert!(
            !has_shell_wrapper(&keep),
            "{rel} routes a production command through an interactive shell"
        );
    }
}

#[test]
fn process_session_setup_has_one_owner() {
    let owner = production_code_clean(&read_source("src/process.rs"));
    assert_eq!(owner.matches("pre_exec(").count(), 1);
    assert_eq!(owner.matches("libc::setsid()").count(), 1);
    let files = production_rust_files();
    for path in files {
        let rel = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .expect("under manifest")
            .to_string_lossy()
            .trim_start_matches('/')
            .to_string();
        if rel == "src/process.rs" {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("readable");
        let cleaned = production_code_clean(&source);
        assert!(
            !cleaned.contains("pre_exec("),
            "{rel} configures process sessions directly"
        );
        assert!(
            !cleaned.contains("libc::setsid()"),
            "{rel} calls setsid directly"
        );
        assert!(
            !cleaned.contains("libc::kill"),
            "{rel} duplicates process-group kill primitives"
        );
    }
    assert!(owner.contains("#![deny(unsafe_code)]"));
    assert!(read_source("src/lib.rs").contains("#![deny(unsafe_code)]"));
    assert!(read_source("src/main.rs").contains("#![deny(unsafe_code)]"));
}

#[test]
fn crate_roots_deny_unsafe_code() {
    for path in ["src/lib.rs", "src/main.rs"] {
        let source = read_source(path);
        assert!(
            source.contains("#![deny(unsafe_code)]"),
            "{path} must enforce crate-wide unsafe denial"
        );
    }
    let process = read_source("src/process.rs");
    assert!(process.contains("#![deny(unsafe_code)]"));
}

fn integration_rust_files() -> Vec<std::path::PathBuf> {
    let manifest = env!("CARGO_MANIFEST_DIR");
    production_rust_files()
        .into_iter()
        .filter(|path| {
            path.strip_prefix(manifest)
                .map(|rel| rel.starts_with("src/integrations"))
                .unwrap_or(false)
        })
        .collect()
}

fn manifest_relative(path: &std::path::Path) -> String {
    path.strip_prefix(env!("CARGO_MANIFEST_DIR"))
        .expect("under manifest")
        .to_string_lossy()
        .trim_start_matches('/')
        .to_string()
}

#[test]
fn integrations_dependency_surface_has_no_new_parsers() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let cargo = fs::read_to_string(format!("{manifest}/Cargo.toml")).expect("Cargo.toml readable");
    for forbidden in [
        "serde_yaml",
        "yaml-rust",
        "yaml-rust2",
        "saphyr",
        "yaml_edit",
        "jsonc-parser",
        "json5",
        "serde_jsonc",
        "toml_edit",
        "toml_edit_next",
    ] {
        assert!(
            !cargo.lines().any(|line| {
                let trimmed = line.trim_start();
                trimmed.starts_with(&format!("{forbidden} "))
                    || trimmed.starts_with(&format!("{forbidden}="))
                    || trimmed.starts_with(&format!("{forbidden}."))
            }),
            "Cargo.toml must not add parser dependency {forbidden}"
        );
    }
    let files = integration_rust_files();
    assert!(
        files.len() >= 15,
        "integration walk must cover the adapter modules, got {}",
        files.len()
    );
    for path in files {
        let rel = manifest_relative(&path);
        let source = fs::read_to_string(&path).expect("readable");
        let cleaned = production_code_clean(&source);
        for forbidden in [
            "toml::",
            "serde_yaml::",
            "yaml_rust::",
            "saphyr::",
            "json5::",
            "jsonc_parser::",
            "serde_jsonc::",
        ] {
            assert!(
                !cleaned.contains(forbidden),
                "{rel} must not use parser API {forbidden}"
            );
        }
        let keep = production_code_for_shell(&source);
        for forbidden in ["npx", "node_modules", "npm install", "yarn add"] {
            assert!(
                !keep.contains(forbidden),
                "{rel} must not invoke Node tooling via {forbidden}"
            );
        }
    }
}

#[test]
fn integration_processes_route_through_bounded_helper() {
    let files = integration_rust_files();
    assert!(
        files.len() >= 15,
        "integration walk must cover the adapter modules"
    );
    for path in files {
        let rel = manifest_relative(&path);
        let source = fs::read_to_string(&path).expect("readable");
        let cleaned = production_code_clean(&source);
        if rel == "src/integrations/bounded.rs" {
            assert!(cleaned.contains("run_bounded_command"));
            assert!(cleaned.contains("run_bounded_command_with_input"));
            assert!(
                !cleaned.contains(".spawn("),
                "{rel} must not spawn directly"
            );
            continue;
        }
        if rel == "src/integrations/execute.rs" {
            assert_eq!(
                cleaned.matches("Command::new").count(),
                1,
                "{rel} may only spawn the rmcp stdio verification client"
            );
            assert!(cleaned.contains("tokio::process::Command::new"));
            assert!(!cleaned.contains("std::process::Command"));
            for helper in [
                "bounded::run_process(",
                "bounded::run_command(",
                "bounded::run_process_with_input(",
            ] {
                assert!(cleaned.contains(helper), "{rel} missing {helper}");
            }
            continue;
        }
        for forbidden in ["Command::new", ".spawn(", "std::process", "tokio::process"] {
            assert!(
                !cleaned.contains(forbidden),
                "{rel} bypasses the bounded process helper with {forbidden}"
            );
        }
    }
    let readback = production_code_clean(&read_source("src/integrations/readback.rs"));
    assert!(readback.contains("bounded::run_readback("));
    assert!(!readback.contains("Command::new"));
    let dispatch = production_code_clean(&read_source("src/commands/integrate.rs"));
    assert!(!dispatch.contains("Command::new"));
}

#[test]
fn integration_writes_stay_strict_json_only() {
    let mut write_sites = Vec::new();
    for path in integration_rust_files() {
        let rel = manifest_relative(&path);
        let source = fs::read_to_string(&path).expect("readable");
        let cleaned = production_code_clean(&source);
        for forbidden in [
            "fs::write",
            "File::create",
            "OpenOptions::new",
            "fs::OpenOptions",
        ] {
            if rel == "src/integrations/json_store.rs" && forbidden == "OpenOptions::new" {
                continue;
            }
            if cleaned.contains(forbidden) {
                write_sites.push(format!("{rel}: {forbidden}"));
            }
        }
        if rel != "src/integrations/json_store.rs" {
            assert!(
                !cleaned.contains("NamedTempFile") && !cleaned.contains(".persist("),
                "{rel} must write only through the strict JSON atomic store"
            );
        }
    }
    assert!(
        write_sites.is_empty(),
        "integration code must write only through strict JSON atomic store: {write_sites:?}"
    );
    let json_store = read_source("src/integrations/json_store.rs");
    let json_clean = production_code_clean(&json_store);
    assert!(json_clean.contains("NamedTempFile::new_in"));
    assert!(json_clean.contains(".persist("));
    assert_eq!(
        json_clean.matches("OpenOptions::new").count(),
        1,
        "strict JSON writer may only create exclusive backups with OpenOptions"
    );
    assert!(json_clean.contains(".create_new(true)"));
    assert!(json_clean.contains("serde_json::from_slice"));
    assert!(json_clean.contains("sync_all"));
    assert!(
        json_store.contains("path.extension() == Some(OsStr::new(\"jsonc\"))"),
        "strict JSON writer must reject JSONC by extension"
    );
    assert!(
        json_store.contains("eggsearch never edits JSONC directly"),
        "strict JSON writer must fail closed on JSONC"
    );
    for forbidden in ["yaml", "toml"] {
        assert!(
            !json_store.to_ascii_lowercase().contains(forbidden),
            "strict JSON writer must not mention or handle {forbidden}"
        );
    }
}

#[test]
fn unsafe_allow_inventory_is_explicit_and_minimal() {
    let allowed: &[(&str, usize)] = &[
        ("src/process.rs", 5),
        ("src/meta/safe_open.rs", 4),
        ("src/fetch/browser/profiles.rs", 2),
    ];
    let files = production_rust_files();
    let mut total = 0usize;
    for path in files {
        let rel = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .expect("under manifest")
            .to_string_lossy()
            .trim_start_matches('/')
            .to_string();
        let source = std::fs::read_to_string(&path).expect("readable");
        let cleaned = production_code_clean(&source);
        let count = cleaned.matches("allow(unsafe_code)").count();
        if count == 0 {
            continue;
        }
        total += count;
        let expected = allowed.iter().find(|(p, _)| *p == rel).map(|(_, c)| *c);
        assert!(
            expected.is_some(),
            "{rel} introduces allow(unsafe_code) outside the explicit inventory"
        );
        assert_eq!(
            count,
            expected.unwrap(),
            "{rel} allow count changed; classify the new site explicitly"
        );
    }
    assert_eq!(
        total, 11,
        "explicit unsafe allow inventory must stay minimal"
    );
}

#[test]
fn scanner_rejects_new_file_process_capture() {
    let fixture = "use std::process::Command;\nfn f() {\n    let mut c = Command::new(\"git\");\n    let _ = c.output();\n}\n";
    let cleaned = production_code_clean(fixture);
    assert!(has_output_call(&cleaned));
    let commented = "// let _ = c.output();\nfn f() {}\n";
    assert!(!has_output_call(&production_code_clean(commented)));
    let in_string = "fn f() { let s = \".output()\"; }\n";
    assert!(!has_output_call(&production_code_clean(in_string)));
    let multiline = "fn f() {\n    let _ = c.output\n        ();\n}\n";
    assert!(has_output_call(&production_code_clean(multiline)));
    let qualified = "fn f() {\n    let _ = std::process::Command::new(\"git\").output();\n}\n";
    assert!(has_output_call(&production_code_clean(qualified)));
    let test_only = "#[cfg(test)]\nmod tests {\n    fn f() { let _ = c.output(); }\n}\nfn g() {}\n";
    assert!(!has_output_call(&production_code_clean(test_only)));
}

#[test]
fn scanner_rejects_new_file_unsafe_and_shell() {
    let unsafe_outside = "fn f() { unsafe { libc::kill(1, 9); } }\n";
    let cleaned = production_code_clean(unsafe_outside);
    assert!(cleaned.contains("unsafe"));
    let shell = "fn f() { let mut c = Command::new(\"sh\"); }\n";
    assert!(has_shell_wrapper(&production_code_for_shell(shell)));
    let shell_qualified = "fn f() { let mut c = tokio::process::Command::new(\"bash\"); }\n";
    assert!(has_shell_wrapper(&production_code_for_shell(
        shell_qualified
    )));
    let shell_comment = "// Command::new(\"sh\")\nfn f() {}\n";
    assert!(!has_shell_wrapper(&production_code_for_shell(
        shell_comment
    )));
    let shell_string_only = "fn f() { let s = \"sh\"; }\n";
    assert!(!has_shell_wrapper(&production_code_for_shell(
        shell_string_only
    )));
    let nonshell = "fn f() { let mut c = Command::new(\"git\"); }\n";
    assert!(!has_shell_wrapper(&production_code_for_shell(nonshell)));
    let test_shell = "#[cfg(test)]\nmod tests { fn f() { let _ = Command::new(\"sh\"); } }\n";
    assert!(!has_shell_wrapper(&production_code_for_shell(test_shell)));
}

#[test]
fn dependency_security_workflow_is_scheduled_and_dispatchable() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let workflow = std::fs::read_to_string(format!(
        "{manifest}/.github/workflows/dependency-security.yml"
    ))
    .expect("readable");
    assert!(workflow.contains("schedule:"));
    assert!(workflow.contains("cron: '0 9 * * 1'"));
    assert!(workflow.contains("workflow_dispatch:"));
    assert!(workflow.contains("cargo-deny"));
}

#[test]
fn no_path_based_reads_in_safe_open() {
    let source = read_source("src/meta/safe_open.rs");
    let non_test = strip_test_code(&source);

    let forbidden = ["std::fs::read(", "std::fs::read_to_string("];
    for pattern in &forbidden {
        assert!(
            !non_test.contains(pattern),
            "safe_open.rs (non-test) contains forbidden path-based read: {pattern}"
        );
    }
}

#[test]
fn no_object_sha_in_commit_urls() {
    let source = read_source("src/meta/forge_adapter/urls.rs");

    // Find the build_entry_urls function body
    let fn_start = source
        .find("fn build_entry_urls(")
        .expect("build_entry_urls not found");
    let fn_body = &source[fn_start..];

    // Verify that object_sha is explicitly suppressed (let _ = object_sha)
    assert!(
        fn_body.contains("let _ = object_sha;"),
        "build_entry_urls must explicitly suppress object_sha (let _ = object_sha;)"
    );

    // Verify that object_sha is NOT passed to any URL builder function
    // (github_permalink_url, gitlab_browser_url, etc. should use commit_sha, not object_sha)
    let lines: Vec<&str> = fn_body.lines().collect();
    let mut fn_end = lines.len();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 && line.trim().starts_with("fn ") {
            fn_end = i;
            break;
        }
    }
    let fn_only = &fn_body.lines().take(fn_end).collect::<Vec<_>>().join("\n");

    let url_fns = [
        "github_permalink_url",
        "github_raw_permalink_url",
        "github_browser_url",
        "github_raw_url",
        "gitlab_browser_url",
        "gitlab_raw_url",
        "codeberg_browser_url",
        "codeberg_raw_url",
        "gitea_browser_url",
        "gitea_raw_url",
    ];
    for url_fn in &url_fns {
        for line in fn_only.lines() {
            if line.contains(url_fn) && line.contains("object_sha") {
                panic!(
                    "build_entry_urls passes object_sha to {url_fn}; \
                     must use commit_sha for immutable permalinks"
                );
            }
        }
    }
}

#[test]
fn no_process_exit_in_native_smoke_tests() {
    let source = read_source("tests/native_forge_smoke.rs");
    assert!(
        !source.contains("std::process::exit(0)"),
        "native smoke tests must not call std::process::exit(0); \
         each test must skip independently without terminating the process"
    );
}

#[test]
fn no_first_only_intended_roles_conversion() {
    let sources = [
        read_source("src/core/retrieval_status.rs"),
        read_source("src/core/evidence_postprocess.rs"),
    ];
    for source in &sources {
        let non_test = strip_test_code(source);
        let lines: Vec<&str> = non_test.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if line.contains("intended_roles") && line.contains(".first()") {
                let context_start = i.saturating_sub(2);
                let context_end = (i + 3).min(lines.len());
                let context: Vec<&str> = lines[context_start..context_end].to_vec();
                panic!(
                    "found .first() on intended_roles at line {}: {:?}. \
                     Must expand across all roles, not only the first.",
                    i + 1,
                    context
                );
            }
        }
    }
}

#[test]
fn no_rq_label_role_derivation_in_dispatch() {
    for path in [
        "src/meta/dispatch/types.rs",
        "src/meta/dispatch/execution.rs",
    ] {
        let source = read_source(path);
        let non_test = strip_test_code(&source);
        assert!(
            !non_test.contains("rq_"),
            "{path} must not derive roles from rq_ labels; \
             roles must come from PlannedSubquery.intended_roles"
        );
    }
}

#[test]
fn no_silent_if_let_ok_around_native_advisory() {
    let source = read_source("src/meta/security_search.rs");
    let non_test = strip_test_code(&source);

    let lines: Vec<&str> = non_test.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if line.contains("lookup_advisory") || line.contains("query_advisories_by_package") {
            let context_start = i.saturating_sub(1);
            let context_end = (i + 5).min(lines.len());
            let context_block: String = lines[context_start..context_end].join("\n");
            if context_block.contains("if let Ok") {
                panic!(
                    "native advisory operation at line {} uses if let Ok pattern; \
                     must handle Ok(Some), Ok(None), and Err explicitly",
                    i + 1
                );
            }
        }
    }
}

#[test]
fn native_advisory_outcomes_are_provider_scoped_and_error_visible() {
    let source = read_source("src/meta/adapter/advisory.rs");
    let scoped_start = source
        .find("pub async fn lookup_advisory_scoped")
        .expect("scoped lookup exists");
    let aggregate_start = source[scoped_start..]
        .find("pub async fn lookup_advisory(")
        .map(|offset| scoped_start + offset)
        .expect("aggregate lookup exists");
    let scoped = &source[scoped_start..aggregate_start];
    assert!(!scoped.contains("Err(_) => continue"));
    assert!(!scoped.contains("Ok(None) => continue"));
    assert!(scoped.contains("provider_id"));
    assert!(scoped.contains("CapabilityUnavailable"));
    assert!(scoped.contains("InterruptedByDeadline"));

    let security = read_source("src/meta/security_search.rs");
    assert!(!security.contains("Err(_) => continue"));
    assert!(security.contains("outcome.provider_id"));
    assert!(security.contains("SkippedCapabilityUnavailable"));
}

#[test]
fn capability_dispatch_preserves_partial_roles() {
    let types = read_source("src/meta/dispatch/types.rs");
    let execution = read_source("src/meta/dispatch/execution.rs");
    let combined = format!("{types}\n{execution}");
    assert!(combined.contains("CapabilityDisposition::PartiallySupported"));
    assert!(combined.contains("CapabilityDisposition::Unsupported"));
    assert!(combined.contains("SkippedCapabilityUnavailable"));
    assert!(!combined.contains("any(|role| !engine.supports_role(role))"));
    assert!(!combined.contains("any(|r| !engine.supports_role(r))"));
}

#[test]
fn no_fallback_mode_in_native_smoke() {
    let source = read_source("tests/native_forge_smoke.rs");
    let lower = source.to_lowercase();
    let forbidden = ["fallback", "fallback_mode", "generic fallback"];
    for pattern in &forbidden {
        assert!(
            !lower.contains(pattern),
            "native smoke tests must not accept fallback mode; \
             found '{pattern}' in native_forge_smoke.rs"
        );
    }
}

#[test]
fn postprocess_called_with_workflow_model_for_non_web_tools() {
    // Check adapter repo/research modules: repo_search and research_search must pass Some(model)
    let repo_source = read_source("src/meta/adapter/repo.rs");
    let repo_non_test = strip_test_code(&repo_source);

    // repo_search postprocess call
    let repo_idx = repo_non_test
        .find("fn repo_search(")
        .expect("repo_search not found in adapter/repo.rs");
    let repo_section = &repo_non_test[repo_idx..];
    let repo_postprocess_start = repo_section
        .find("evidence_postprocess::postprocess(")
        .expect("postprocess call not found in repo_search");
    let repo_postprocess_end =
        repo_section[repo_postprocess_start..].find(')').unwrap() + repo_postprocess_start;
    let repo_call = &repo_section[repo_postprocess_start..=repo_postprocess_end];
    assert!(
        repo_call.contains("workflow_model.as_ref()"),
        "repo_search postprocess must pass workflow_model.as_ref(), got: {repo_call}"
    );

    // research_search postprocess call
    let research_source = read_source("src/meta/adapter/research.rs");
    let research_non_test = strip_test_code(&research_source);
    let research_idx = research_non_test
        .find("fn research_search(")
        .expect("research_search not found in adapter/research.rs");
    let research_section = &research_non_test[research_idx..];
    let research_postprocess_start = research_section
        .find("evidence_postprocess::postprocess(")
        .expect("postprocess call not found in research_search");
    let research_postprocess_end = research_section[research_postprocess_start..]
        .find(')')
        .unwrap()
        + research_postprocess_start;
    let research_call = &research_section[research_postprocess_start..=research_postprocess_end];
    assert!(
        research_call.contains("workflow_model.as_ref()"),
        "research_search postprocess must pass workflow_model.as_ref(), got: {research_call}"
    );

    // Check security_search.rs: must pass Some(model)
    let security_source = read_source("src/meta/security_search.rs");
    let security_non_test = strip_test_code(&security_source);
    let sec_postprocess_start = security_non_test
        .find("evidence_postprocess::postprocess(")
        .expect("postprocess call not found in security_search.rs");
    let sec_postprocess_end = security_non_test[sec_postprocess_start..]
        .find(')')
        .unwrap()
        + sec_postprocess_start;
    let sec_call = &security_non_test[sec_postprocess_start..=sec_postprocess_end];
    assert!(
        sec_call.contains("workflow_model.as_ref()"),
        "security_search postprocess must pass workflow_model.as_ref(), got: {sec_call}"
    );
}

#[test]
fn git_runner_drains_stdout_before_stderr_concurrently() {
    let source = read_source("src/process.rs");
    let non_test = strip_test_code(&source);

    let has_stdout_thread = non_test.contains("std::thread::spawn")
        && non_test
            .lines()
            .any(|l| l.contains("stdout") && l.contains("thread"));
    assert!(
        has_stdout_thread,
        "run_bounded_command must drain stdout and stderr concurrently using threads, \
         not sequentially. Currently reads stdout to completion before stderr."
    );
}

#[test]
fn forge_has_aggregate_byte_budget_type() {
    let source = read_source("src/meta/forge_adapter/budget.rs");
    let non_test = strip_test_code(&source);

    assert!(
        non_test.contains("struct ForgeReadBudget"),
        "forge_adapter/budget.rs must define ForgeReadBudget for aggregate byte enforcement. \
         Currently uses bare total_bytes: &mut usize without formal budget."
    );
}

#[test]
fn all_forge_response_paths_bounded() {
    let non_test = [
        "src/meta/forge_adapter/mod.rs",
        "src/meta/forge_adapter/budget.rs",
        "src/meta/forge_adapter/github.rs",
        "src/meta/forge_adapter/gitlab.rs",
        "src/meta/forge_adapter/gitea.rs",
        "src/meta/forge_adapter/urls.rs",
    ]
    .iter()
    .map(|path| strip_test_code(&read_source(path)))
    .collect::<Vec<_>>()
    .join("\n");

    // Every response from a forge API must go through read_bounded_response
    // or read_bounded_body. Verify no direct .bytes_stream() usage outside
    // of these two functions and read_error_body_preview.
    let bounded_fns = [
        "fn read_with_budget",
        "fn read_bounded_body",
        "fn read_bounded_response",
        "fn read_error_body_preview",
    ];

    // Find all bytes_stream() usages and verify the nearest preceding fn
    // declaration is one of the bounded read functions.
    let lines: Vec<&str> = non_test.lines().collect();
    for (line_num, line) in lines.iter().enumerate() {
        if line.contains("bytes_stream()") {
            let nearest_fn = lines.iter().take(line_num).rev().find_map(|l| {
                let t = l.trim();
                if (t.starts_with("fn ")
                    || t.starts_with("pub ")
                    || t.starts_with("pub(crate) ")
                    || t.starts_with("async fn "))
                    && t.contains("fn ")
                {
                    Some(*l)
                } else {
                    None
                }
            });
            let in_bounded =
                nearest_fn.is_some_and(|fn_line| bounded_fns.iter().any(|f| fn_line.contains(f)));
            assert!(
                in_bounded,
                "bytes_stream() at line {} is outside bounded read functions; \
                 all forge responses must use read_bounded_body/read_bounded_response",
                line_num + 1
            );
        }
    }
}

#[test]
fn no_single_native_advisory_operations_constant() {
    let source = read_source("src/meta/security_search.rs");
    let non_test = strip_test_code(&source);
    assert!(
        !non_test.contains("MAX_NATIVE_ADVISORY_OPERATIONS"),
        "security_search.rs must use separate MAX_NATIVE_ADVISORY_IDENTIFIERS and \
         MAX_NATIVE_ADVISORY_PROVIDER_OPERATIONS constants, not a single \
         MAX_NATIVE_ADVISORY_OPERATIONS constant"
    );
    assert!(
        non_test.contains("MAX_NATIVE_ADVISORY_IDENTIFIERS"),
        "security_search.rs must define MAX_NATIVE_ADVISORY_IDENTIFIERS"
    );
    assert!(
        non_test.contains("MAX_NATIVE_ADVISORY_PROVIDER_OPERATIONS"),
        "security_search.rs must define MAX_NATIVE_ADVISORY_PROVIDER_OPERATIONS"
    );
}

#[test]
fn native_operation_budget_has_reserve_methods() {
    let source = read_source("src/meta/security_search.rs");
    let non_test = strip_test_code(&source);
    assert!(
        non_test.contains("struct NativeOperationBudget"),
        "security_search.rs must define NativeOperationBudget struct"
    );
    assert!(
        non_test.contains("fn reserve_identifier"),
        "NativeOperationBudget must have reserve_identifier method"
    );
    assert!(
        non_test.contains("fn reserve_providers"),
        "NativeOperationBudget must have reserve_providers method"
    );
}

#[test]
fn record_package_outcomes_emits_two_attempts_per_provider() {
    let source = read_source("src/meta/security_search.rs");
    let non_test = strip_test_code(&source);
    let fn_start = non_test
        .find("fn record_package_outcomes(")
        .expect("record_package_outcomes not found");
    let fn_body = &non_test[fn_start..];
    assert!(
        fn_body.contains("ManifestOrDependencyMetadata"),
        "record_package_outcomes must emit a dependency attempt with \
         ManifestOrDependencyMetadata role"
    );
    assert!(
        fn_body.contains("AuthoritativeSecurityAdvisory"),
        "record_package_outcomes must emit an advisory attempt with \
         AuthoritativeSecurityAdvisory role"
    );
    assert!(
        !fn_body.contains("vec![EvidenceRole::AuthoritativeSecurityAdvisory, EvidenceRole::ManifestOrDependencyMetadata]"),
        "record_package_outcomes must not create a single attempt with both roles; \
         each role must be a separate attempt"
    );
}

#[test]
fn retrieval_dimension_state_has_all_variants() {
    let source = read_source("src/core/retrieval_status.rs");
    let required = [
        "Satisfied",
        "CompletedNoMatch",
        "Failed",
        "SkippedByPolicy",
        "CapabilityUnavailable",
        "Interrupted",
        "Partial",
        "NotApplicable",
    ];
    for variant in &required {
        assert!(
            source.contains(variant),
            "RetrievalDimensionState must include variant: {variant}"
        );
    }
}

#[test]
fn validate_attempt_ledger_is_public() {
    let source = read_source("src/core/retrieval_status.rs");
    assert!(
        source.contains("pub fn validate_attempt_ledger"),
        "validate_attempt_ledger must be public"
    );
    assert!(
        source.contains("pub enum AttemptLedgerViolation"),
        "AttemptLedgerViolation must be public"
    );
}

#[test]
fn summarize_retrieval_with_attempts_is_public() {
    let source = read_source("src/core/retrieval_status.rs");
    assert!(
        source.contains("pub fn summarize_retrieval_with_attempts"),
        "summarize_retrieval_with_attempts must be public"
    );
    assert!(
        source.contains("pub struct AttemptSummaryCounts"),
        "AttemptSummaryCounts must be public"
    );
}

#[test]
fn dimension_status_has_state_field() {
    let source = read_source("src/core/retrieval_status.rs");
    assert!(
        source.contains("state: Option<RetrievalDimensionState>"),
        "RetrievalDimensionStatus must have state: Option<RetrievalDimensionState> field"
    );
}

#[test]
fn response_summary_has_dimension_count_fields() {
    let source = read_source("src/core/retrieval_status.rs");
    let required = [
        "attempted_dimension_count",
        "completed_dimension_count",
        "failed_dimension_count",
        "not_applicable_count",
    ];
    for field in &required {
        assert!(
            source.contains(field),
            "ResponseRetrievalSummary must have field: {field}"
        );
    }
}

#[test]
fn stable_tool_registration_count_and_names() {
    let source = read_source("src/mcp/server.rs");
    let expected = [
        "web_search",
        "fetch",
        "knowledge_brief",
        "provider_status",
        "repo_search",
        "repo_map",
        "security_search",
        "research_search",
        "build_evidence_bundle",
    ];
    let aliases = ["web_fetch", "batch_fetch", "repo_fetch"];
    for name in &expected {
        assert!(
            source.contains(&format!("name = \"{name}\"")),
            "server.rs must register tool `{name}`"
        );
    }
    for alias in aliases {
        assert!(
            source.contains(&format!("name = \"{alias}\"")),
            "server.rs must register compatibility alias {alias}"
        );
        assert!(
            !ToolName::ALL.iter().any(|tool| tool.as_str() == alias),
            "compatibility alias {alias} must stay out of ToolName::ALL"
        );
        assert!(
            !STABLE_TOOL_NAMES.contains(&alias),
            "compatibility alias {alias} must stay out of STABLE_TOOL_NAMES"
        );
        for preset in advertisement::ALL_PRESETS {
            assert!(
                !advertisement::tools_for(*preset).contains(&alias),
                "compatibility alias {alias} must stay out of {preset:?}"
            );
        }
    }
    assert_eq!(
        source.matches("name = \"").count(),
        expected.len() + aliases.len(),
        "server.rs must register exactly the canonical tools and named compatibility aliases"
    );
    assert!(
        !source.contains("local_search"),
        "server.rs must never return legacy local_search"
    );
    assert!(
        !source.contains("search_and_fetch"),
        "server.rs must never return legacy search_and_fetch"
    );
}

#[test]
fn no_direct_domain_orchestration_in_transport_modules() {
    for path in ["src/mcp/server.rs", "src/mcp/http.rs"] {
        let source = read_source(path);
        let non_test = strip_test_code(&source);
        for forbidden in [
            "build_repo_search_plan",
            "build_research_search_plan",
            "dispatch_subqueries",
            "aggregate_rrf",
            "convert_aggregated",
            "analyze_research_evidence",
        ] {
            assert!(
                !non_test.contains(forbidden),
                "{path} must not contain domain orchestration `{forbidden}`; call tool seams instead"
            );
        }
    }
}

#[test]
fn modular_tool_and_adapter_layout() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    assert!(
        !std::path::Path::new(&format!("{manifest}/src/mcp/tools.rs")).exists(),
        "src/mcp/tools.rs must be replaced by src/mcp/tools/ directory"
    );
    assert!(
        !std::path::Path::new(&format!("{manifest}/src/meta/adapter.rs")).exists(),
        "src/meta/adapter.rs must be decomposed into src/meta/adapter/ modules"
    );
    assert!(
        std::path::Path::new(&format!("{manifest}/src/mcp/tools/mod.rs")).exists(),
        "src/mcp/tools/mod.rs must exist"
    );
    assert!(
        std::path::Path::new(&format!("{manifest}/src/meta/adapter/mod.rs")).exists(),
        "src/meta/adapter/mod.rs must exist"
    );
    assert!(
        !std::path::Path::new(&format!("{manifest}/tests/integration.rs")).exists(),
        "tests/integration.rs must be partitioned into behavioral suites"
    );
    for suite in [
        "tests/mcp_tools.rs",
        "tests/web_search_integration.rs",
        "tests/web_fetch_integration.rs",
        "tests/provider_routing.rs",
        "tests/repo_workflow.rs",
        "tests/research_workflow.rs",
        "tests/security_workflow.rs",
        "tests/evidence_contract.rs",
    ] {
        assert!(
            std::path::Path::new(&format!("{manifest}/{suite}")).exists(),
            "{suite} must exist"
        );
    }
    let oversized: Vec<String> = [
        "src/mcp/tools/common.rs",
        "src/mcp/tools/web_search.rs",
        "src/mcp/tools/repo_search.rs",
        "src/mcp/tools/research_search.rs",
        "src/mcp/tools/provider_status.rs",
        "src/mcp/tools/web_fetch.rs",
        "src/mcp/tools/repo_fetch.rs",
        "src/mcp/tools/repo_map.rs",
        "src/mcp/tools/batch_fetch.rs",
        "src/mcp/tools/security_search.rs",
        "src/mcp/tools/evidence_bundle.rs",
        "src/meta/adapter/mod.rs",
        "src/meta/adapter/error.rs",
        "src/meta/adapter/advisory.rs",
        "src/meta/adapter/status.rs",
        "src/meta/adapter/web.rs",
        "src/meta/adapter/repo.rs",
        "src/meta/adapter/research.rs",
        "src/meta/adapter/security.rs",
        "src/meta/adapter/execution.rs",
        "src/meta/adapter/normalization.rs",
        "src/meta/adapter/builders.rs",
        "src/meta/workflow.rs",
        "src/meta/fetch_ranking.rs",
    ]
    .iter()
    .filter_map(|rel| {
        let content = read_source(rel);
        let lines = content.lines().count();
        (lines > 1600).then(|| format!("{rel} ({lines} lines)"))
    })
    .collect();
    assert!(
        oversized.is_empty(),
        "src modules exceed warning size (1600 lines), split further: {oversized:?}"
    );
}

#[test]
fn workflows_consume_shared_primitives() {
    for path in [
        "src/meta/suggested_fetches.rs",
        "src/meta/research_suggested_fetches.rs",
        "src/meta/security_suggested_fetches.rs",
    ] {
        let source = read_source(path);
        assert!(
            source.contains("FetchCandidateBuilder"),
            "{path} must construct candidates via shared FetchCandidateBuilder"
        );
    }
    for path in [
        "src/meta/adapter/repo.rs",
        "src/meta/adapter/research.rs",
        "src/meta/adapter/security.rs",
        "src/meta/security_search.rs",
    ] {
        let source = read_source(path);
        assert!(
            source.contains("RetrievalAttemptSet"),
            "{path} must record attempts via shared RetrievalAttemptSet"
        );
    }
}

#[test]
fn orchestration_module_size_ratchet() {
    let ceilings: &[(&str, usize, usize)] = &[
        ("src/meta/dispatch/mod.rs", 100, 81_920),
        ("src/meta/dispatch/types.rs", 400, 81_920),
        ("src/meta/dispatch/execution.rs", 2300, 100_000),
        ("src/meta/forge_adapter/mod.rs", 1200, 81_920),
        ("src/meta/forge_adapter/policy.rs", 400, 40_960),
        ("src/meta/forge_adapter/budget.rs", 300, 40_960),
        ("src/meta/forge_adapter/github.rs", 600, 81_920),
        ("src/meta/forge_adapter/gitlab.rs", 500, 81_920),
        ("src/meta/forge_adapter/gitea.rs", 550, 81_920),
        ("src/meta/forge_adapter/urls.rs", 180, 20_480),
        ("src/meta/local_backend.rs", 2700, 100_000),
        ("src/meta/evidence_bundle.rs", 2200, 81_920),
        ("src/meta/dependency_parse/mod.rs", 800, 81_920),
        ("src/meta/dependency_parse/cargo.rs", 400, 81_920),
        ("src/meta/dependency_parse/npm.rs", 400, 81_920),
        ("src/meta/dependency_parse/yarn.rs", 400, 81_920),
        ("src/meta/dependency_parse/yarn_berry.rs", 400, 81_920),
        ("src/meta/dependency_parse/pnpm.rs", 400, 81_920),
        ("src/meta/dependency_parse/pnpm_v9.rs", 400, 81_920),
        ("src/meta/dependency_parse/go.rs", 400, 81_920),
        ("src/meta/dependency_parse/python.rs", 400, 81_920),
        ("src/meta/dependency_parse/python_locks.rs", 400, 81_920),
        ("src/meta/dependency_parse/ruby.rs", 400, 81_920),
        ("src/meta/dependency_parse/composer.rs", 400, 81_920),
        ("src/meta/dependency_parse/maven.rs", 400, 81_920),
        ("src/meta/dependency_parse/gradle.rs", 400, 81_920),
        ("src/meta/dependency_parse/dotnet.rs", 400, 81_920),
        ("src/meta/dependency_parse/nuget.rs", 400, 81_920),
        ("src/meta/dependency_parse/containers.rs", 400, 81_920),
        ("src/meta/dependency_parse/github_actions.rs", 400, 81_920),
        ("src/meta/local_inventory_cache.rs", 1800, 60_000),
        ("src/meta/fetch_ranking.rs", 1600, 81_920),
        ("src/meta/local_inventory.rs", 1600, 81_920),
        ("src/meta/local_symbols.rs", 1600, 81_920),
        ("src/meta/security_search.rs", 1700, 70_000),
        ("src/meta/suggested_fetches.rs", 1600, 81_920),
        ("src/meta/provider_diagnostics.rs", 2200, 81_920),
        ("src/meta/package_resolver.rs", 1700, 60_000),
        ("src/meta/research_workflow.rs", 1900, 81_920),
        ("src/meta/adapter/tests.rs", 2760, 100_000),
        ("src/meta/knowledge_delta/execute.rs", 1600, 81_920),
        ("src/meta/engines/startpage_tests.rs", 1800, 81_920),
        ("src/meta/challenge/anubis_tests.rs", 1750, 81_920),
        // Over the ordinary 1600-line / 80 KB ceiling. Frozen here so the debt
        // is explicit and cannot grow; split when touched.
        ("src/core/security.rs", 1750, 70_000),
        ("src/core/config.rs", 2090, 83_000),
        ("src/core/provider.rs", 2800, 115_000),
        ("src/fetch/span.rs", 2750, 81_920),
        ("src/fetch/client.rs", 2600, 100_000),
        ("src/core/retrieval_status.rs", 2300, 95_000),
        ("src/fetch/pdf.rs", 2100, 70_000),
        ("src/startup.rs", 1800, 62_000),
        ("src/core/identity.rs", 1750, 60_000),
        ("src/core/repo_fetch.rs", 1650, 60_000),
    ];
    for (path, max_lines, max_bytes) in ceilings {
        let content = read_source(path);
        let lines = content.lines().count();
        let bytes = content.len();
        assert!(
            lines <= *max_lines,
            "{path} has {lines} lines, exceeding ratchet ceiling {max_lines}; split further rather than growing the module (007)"
        );
        assert!(
            bytes <= *max_bytes,
            "{path} has {bytes} bytes, exceeding ratchet ceiling {max_bytes}; split further rather than growing the module (007)"
        );
    }
}

#[test]
fn ordinary_module_size_ceiling_enforced() {
    /// The ordinary ceiling from AGENTS.md. Anything above must appear in
    /// `orchestration_module_size_ratchet` with an explicit ceiling.
    const MAX_LINES: usize = 1600;
    const MAX_BYTES: usize = 80 * 1024;

    const RATCHETED: &[&str] = &[
        "src/meta/dispatch/mod.rs",
        "src/meta/dispatch/types.rs",
        "src/meta/dispatch/execution.rs",
        "src/meta/forge_adapter/mod.rs",
        "src/meta/forge_adapter/policy.rs",
        "src/meta/forge_adapter/budget.rs",
        "src/meta/forge_adapter/github.rs",
        "src/meta/forge_adapter/gitlab.rs",
        "src/meta/forge_adapter/gitea.rs",
        "src/meta/forge_adapter/urls.rs",
        "src/meta/local_backend.rs",
        "src/meta/evidence_bundle.rs",
        "src/meta/dependency_parse/mod.rs",
        "src/meta/dependency_parse/cargo.rs",
        "src/meta/dependency_parse/npm.rs",
        "src/meta/dependency_parse/yarn.rs",
        "src/meta/dependency_parse/yarn_berry.rs",
        "src/meta/dependency_parse/pnpm.rs",
        "src/meta/dependency_parse/pnpm_v9.rs",
        "src/meta/dependency_parse/go.rs",
        "src/meta/dependency_parse/python.rs",
        "src/meta/dependency_parse/python_locks.rs",
        "src/meta/dependency_parse/ruby.rs",
        "src/meta/dependency_parse/composer.rs",
        "src/meta/dependency_parse/maven.rs",
        "src/meta/dependency_parse/gradle.rs",
        "src/meta/dependency_parse/dotnet.rs",
        "src/meta/dependency_parse/nuget.rs",
        "src/meta/dependency_parse/containers.rs",
        "src/meta/dependency_parse/github_actions.rs",
        "src/meta/local_inventory_cache.rs",
        "src/meta/fetch_ranking.rs",
        "src/meta/local_inventory.rs",
        "src/meta/local_symbols.rs",
        "src/meta/security_search.rs",
        "src/meta/suggested_fetches.rs",
        "src/meta/provider_diagnostics.rs",
        "src/meta/research_workflow.rs",
        "src/meta/adapter/tests.rs",
        "src/meta/knowledge_delta/execute.rs",
        "src/meta/engines/startpage_tests.rs",
        "src/meta/challenge/anubis_tests.rs",
        "src/core/security.rs",
        "src/core/config.rs",
        "src/core/provider.rs",
        "src/meta/package_resolver.rs",
        "src/fetch/span.rs",
        "src/fetch/client.rs",
        "src/core/retrieval_status.rs",
        "src/fetch/pdf.rs",
        "src/startup.rs",
        "src/fetch/cache.rs",
        "src/core/identity.rs",
        "src/core/repo_fetch.rs",
    ];

    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut offenders: Vec<(String, usize, usize)> = Vec::new();
    let mut stack = vec![manifest];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", dir.display()));
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let content = std::fs::read_to_string(&path).expect("readable source file");
            let lines = content.lines().count();
            let bytes = content.len();
            if lines <= MAX_LINES && bytes <= MAX_BYTES {
                continue;
            }
            let rel = path
                .strip_prefix(env!("CARGO_MANIFEST_DIR"))
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if RATCHETED.contains(&rel.as_str()) {
                continue;
            }
            offenders.push((rel, lines, bytes));
        }
    }
    offenders.sort();

    assert!(
        offenders.is_empty(),
        "module(s) exceed the ordinary {MAX_LINES}-line / {MAX_BYTES}-byte ceiling without an explicit \
         ratchet entry in orchestration_module_size_ratchet: {offenders:?} (007)"
    );
}

#[test]
fn decomposed_dispatch_layout() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    assert!(
        !std::path::Path::new(&format!("{manifest}/src/meta/dispatch.rs")).exists(),
        "src/meta/dispatch.rs must stay decomposed into src/meta/dispatch/ modules (007-B)"
    );
    for module in [
        "src/meta/dispatch/mod.rs",
        "src/meta/dispatch/types.rs",
        "src/meta/dispatch/execution.rs",
    ] {
        assert!(
            std::path::Path::new(&format!("{manifest}/{module}")).exists(),
            "{module} must exist (007-B)"
        );
    }
    let types = read_source("src/meta/dispatch/types.rs");
    assert!(
        types.contains("struct DispatchJob")
            && types.contains("struct DispatchConfig")
            && types.contains("struct DispatchOutput"),
        "dispatch/types.rs must own orchestration types (007-B)"
    );
    assert!(
        !strip_test_code(&types).contains("fn dispatch_parallel("),
        "dispatch/types.rs must not own execution mechanics (007-B)"
    );
    let execution = read_source("src/meta/dispatch/execution.rs");
    assert!(
        execution.contains("fn dispatch_parallel("),
        "dispatch/execution.rs must own bounded concurrent dispatch mechanics (007-B)"
    );
}

#[test]
fn decomposed_dependency_layout() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    assert!(
        !std::path::Path::new(&format!("{manifest}/src/meta/dependency_parse.rs")).exists(),
        "src/meta/dependency_parse.rs must stay decomposed into src/meta/dependency_parse/ modules (007-E)"
    );
    for module in [
        "src/meta/dependency_parse/mod.rs",
        "src/meta/dependency_parse/cargo.rs",
        "src/meta/dependency_parse/npm.rs",
        "src/meta/dependency_parse/yarn.rs",
        "src/meta/dependency_parse/yarn_berry.rs",
        "src/meta/dependency_parse/pnpm.rs",
        "src/meta/dependency_parse/pnpm_v9.rs",
        "src/meta/dependency_parse/go.rs",
        "src/meta/dependency_parse/python.rs",
        "src/meta/dependency_parse/python_locks.rs",
        "src/meta/dependency_parse/ruby.rs",
        "src/meta/dependency_parse/composer.rs",
        "src/meta/dependency_parse/maven.rs",
        "src/meta/dependency_parse/gradle.rs",
        "src/meta/dependency_parse/dotnet.rs",
        "src/meta/dependency_parse/nuget.rs",
        "src/meta/dependency_parse/containers.rs",
        "src/meta/dependency_parse/github_actions.rs",
    ] {
        assert!(
            std::path::Path::new(&format!("{manifest}/{module}")).exists(),
            "{module} must exist (007-E)"
        );
    }
    let dispatch = read_source("src/meta/dependency_parse/mod.rs");
    assert!(
        dispatch.contains("pub fn parse_dependency_file("),
        "dependency_parse/mod.rs must own the normalized dispatch contract (007-E)"
    );
    for forbidden in [
        "fn parse_cargo_lock(",
        "fn parse_go_mod(",
        "fn parse_pom_xml(",
    ] {
        assert!(
            !strip_test_code(&dispatch).contains(forbidden),
            "dependency_parse/mod.rs must not own ecosystem parsing `{forbidden}`; each ecosystem lives in its own submodule (007-E)"
        );
    }
}

#[test]
fn evidence_bundle_owns_packaging_not_ranking() {
    let bundle = read_source("src/meta/evidence_bundle.rs");
    let bundle_non_test = strip_test_code(&bundle);
    assert!(
        bundle_non_test.contains("fn build_evidence_bundle("),
        "evidence_bundle.rs must own deterministic handoff packaging"
    );
    for forbidden in [
        "FetchCandidateBuilder",
        "fn rank_and_select(",
        "fn score_candidate(",
        "FetchRankReason",
    ] {
        assert!(
            !bundle_non_test.contains(forbidden),
            "evidence_bundle.rs must not own ranking mechanics `{forbidden}`; ranking lives in fetch_ranking.rs (007-F)"
        );
    }
    let ranking = read_source("src/meta/fetch_ranking.rs");
    let ranking_non_test = strip_test_code(&ranking);
    assert!(
        ranking_non_test.contains("struct FetchCandidateBuilder")
            || ranking_non_test.contains("FetchCandidateBuilder"),
        "fetch_ranking.rs must own FetchCandidateBuilder"
    );
    assert!(
        ranking_non_test.contains("fn rank_and_select("),
        "fetch_ranking.rs must own rank_and_select"
    );
    for forbidden in [
        "build_evidence_bundle(",
        "EvidenceBundle",
        "fn compute_gaps(",
    ] {
        assert!(
            !ranking_non_test.contains(forbidden),
            "fetch_ranking.rs must not own domain packaging `{forbidden}`; packaging lives in evidence_bundle.rs (007-F)"
        );
    }
}

#[test]
fn canonical_helpers_have_single_owner() {
    let canonical = read_source("src/mcp/tools/canonical.rs");
    for required in [
        "pub fn parse_repo_goal(",
        "pub fn parse_research_goal(",
        "pub fn parse_security_goal(",
        "pub fn resolve_repo_semantics(",
        "pub fn resolve_research_workflow(",
        "pub fn resolve_security_workflow(",
    ] {
        assert!(
            canonical.contains(required),
            "canonical.rs must own shared helper `{required}` (007-G)"
        );
    }
    for (path, forbidden) in [
        ("src/mcp/tools/repo_search.rs", "fn parse_repo_goal("),
        (
            "src/mcp/tools/research_search.rs",
            "fn parse_research_goal(",
        ),
        (
            "src/mcp/tools/security_search.rs",
            "fn parse_security_goal(",
        ),
    ] {
        let source = read_source(path);
        let non_test = strip_test_code(&source);
        assert!(
            !non_test.contains(forbidden),
            "{path} must not duplicate shared helper `{forbidden}`; use canonical.rs instead (007-G)"
        );
    }
    for path in [
        "src/mcp/tools/repo_search.rs",
        "src/mcp/tools/research_search.rs",
        "src/mcp/tools/security_search.rs",
    ] {
        let source = read_source(path);
        assert!(
            source.contains("canonical::"),
            "{path} must resolve workflow semantics via canonical helpers (007-G)"
        );
    }
}

#[test]
fn suggested_fetch_group_helpers_stay_typed() {
    let research = read_source("src/meta/research_suggested_fetches.rs");
    let security = read_source("src/meta/security_suggested_fetches.rs");
    assert!(
        research.contains("fn recommended_extract_mode_for_group(")
            && research.contains("ResearchResultGroupKind"),
        "research suggested fetches must keep typed group helper (007-G: intentional domain-specific, not over-deduplicated)"
    );
    assert!(
        security.contains("fn recommended_extract_mode_for_group(")
            && security.contains("SecurityResultGroupKind"),
        "security suggested fetches must keep typed group helper (007-G: intentional domain-specific, not over-deduplicated)"
    );
}

#[test]
fn compatibility_dead_code_inventory() {
    let allowed_files = [
        "src/core/retrieval_status.rs",
        "src/meta/dispatch/types.rs",
        "src/meta/dispatch/execution.rs",
        "src/meta/engines/crossref.rs",
        "src/meta/engines/gitea_code.rs",
        "src/meta/engines/gitea_issues.rs",
        "src/meta/engines/github_code.rs",
        "src/meta/engines/gitlab_code.rs",
        "src/meta/engines/kev.rs",
        "src/meta/engines/openalex.rs",
        "src/meta/engines/osv.rs",
        "src/meta/engines/semantic_scholar.rs",
        "src/meta/engines/sourcegraph.rs",
        "src/meta/local_backend.rs",
        "src/meta/local_backend_tests.rs",
        "src/meta/local_ignore.rs",
        "src/meta/local_inventory_cache.rs",
        "src/startup.rs",
    ];
    let manifest = env!("CARGO_MANIFEST_DIR");
    let mut total = 0usize;
    let mut unexpected = Vec::new();
    let mut walker = vec![std::path::PathBuf::from(format!("{manifest}/src"))];
    while let Some(dir) = walker.pop() {
        let entries = std::fs::read_dir(&dir).expect("src dir readable");
        for entry in entries {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                walker.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let content = std::fs::read_to_string(&path).expect("readable");
                let count = content.matches("#[allow(dead_code)]").count();
                if count > 0 {
                    total += count;
                    let rel = path
                        .strip_prefix(manifest)
                        .expect("under manifest")
                        .to_string_lossy()
                        .trim_start_matches('/')
                        .to_string();
                    if !allowed_files.contains(&rel.as_str()) {
                        unexpected.push(format!("{rel} ({count})"));
                    }
                }
            }
        }
    }
    assert!(
        unexpected.is_empty(),
        "new #[allow(dead_code)] outside documented inventory (007-H); document exit condition or remove: {unexpected:?}"
    );
    assert!(
        total <= 45,
        "dead_code annotation count grew to {total}, ceiling is 45; classify into required-compatibility/test-only/feature-gated/removable or remove (007-H)"
    );
}

#[test]
fn no_direct_reqwest_in_production_source() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let mut offenders = Vec::new();
    let mut walker = vec![std::path::PathBuf::from(format!("{manifest}/src"))];
    while let Some(dir) = walker.pop() {
        let entries = std::fs::read_dir(&dir).expect("src dir readable");
        for entry in entries {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                walker.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let content = std::fs::read_to_string(&path).expect("readable");
                let non_test = strip_test_code(&content);
                for (i, line) in non_test.lines().enumerate() {
                    let trimmed = line.trim_start();
                    if trimmed.starts_with("//") {
                        continue;
                    }
                    if line.contains("reqwest::") || line.contains("extern crate reqwest") {
                        let rel = path
                            .strip_prefix(manifest)
                            .expect("under manifest")
                            .to_string_lossy()
                            .to_string();
                        offenders.push(format!("{rel}:{}: {trimmed}", i + 1));
                    }
                }
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "direct reqwest usage in production source requires an explicit architecture decision (phase 17 boundary: eggsearch-owned HTTP -> eggfetch-core; MCP Streamable HTTP -> rmcp -> reqwest transitive only): {offenders:?}"
    );
}

#[test]
fn eggfetch_feature_budget_stays_bounded() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let cargo = fs::read_to_string(format!("{manifest}/Cargo.toml")).expect("Cargo.toml readable");
    let section = cargo
        .lines()
        .skip_while(|l| !l.contains("eggfetch-core"))
        .take_while(|l| !l.trim_start().starts_with(']') || l.contains("eggfetch-core"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        section.contains("eggfetch-core"),
        "Cargo.toml must declare eggfetch-core"
    );
    assert!(
        !cargo.lines().any(|l| {
            let t = l.trim_start();
            t.starts_with("reqwest =") || t.starts_with("reqwest=")
        }),
        "Cargo.toml must not declare a direct reqwest dependency (phase 17: rmcp owns its reqwest transitively)"
    );
    for required in [
        "standard-http1",
        "advanced-routing",
        "redirects",
        "tls-rustls",
        "json",
        "compression-gzip",
        "compression-brotli",
        "proxy",
    ] {
        assert!(
            section.contains(required),
            "eggfetch-core feature budget must include `{required}`: {section}"
        );
    }
    for forbidden in [
        "logical-retry",
        "basic-auth",
        "tls-native-roots",
        "http2",
        "http3",
        "cookies",
        "multipart",
    ] {
        assert!(
            !section.contains(forbidden),
            "eggfetch-core feature budget must not enable `{forbidden}` (phase 17 selective split): {section}"
        );
    }
}

#[test]
fn tokio_feature_policy_stays_explicit() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let cargo = fs::read_to_string(format!("{manifest}/Cargo.toml")).expect("Cargo.toml readable");
    let tokio_line = cargo
        .lines()
        .find(|line| line.trim_start().starts_with("tokio ="))
        .expect("Cargo.toml must declare tokio");
    assert!(
        !tokio_line.contains("\"full\""),
        "direct tokio features must stay explicitly qualified rather than returning to full"
    );
    for required in [
        "fs",
        "io-std",
        "io-util",
        "macros",
        "net",
        "process",
        "rt-multi-thread",
        "signal",
        "sync",
        "time",
    ] {
        assert!(
            tokio_line.contains(&format!("\"{required}\"")),
            "direct tokio feature policy must retain `{required}`: {tokio_line}"
        );
    }
}

#[test]
fn default_features_ship_pdf_and_browser() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let cargo = fs::read_to_string(format!("{manifest}/Cargo.toml")).expect("Cargo.toml readable");
    let default_line = cargo
        .lines()
        .find(|line| line.trim_start().starts_with("default ="))
        .expect("Cargo.toml must declare a default feature set");
    for required in ["pdf", "browser", "documents"] {
        assert!(
            default_line.contains(&format!("\"{required}\"")),
            "the default feature set must ship `{required}`: {default_line}"
        );
    }
    assert!(
        !default_line.contains("\"egress\""),
        "egress must stay out of the default feature set: {default_line}"
    );

    let config = fs::read_to_string(format!("{manifest}/src/core/config.rs"))
        .expect("config source readable");
    let browser_default = config
        .split_once("fn default_browser_enabled() -> bool {")
        .map(|(_, rest)| rest.chars().take(120).collect::<String>())
        .expect("config must declare default_browser_enabled");
    assert!(
        browser_default.contains("cfg!(feature = \"browser\")"),
        "browser rendering must default on exactly where the feature is compiled"
    );

    let documents_default = config
        .split_once("fn default_documents_enabled() -> bool {")
        .map(|(_, rest)| rest.chars().take(120).collect::<String>())
        .expect("config must declare default_documents_enabled");
    assert!(
        documents_default.contains("cfg!(feature = \"documents\")"),
        "container documents must default on exactly where the feature is compiled"
    );

    let release = fs::read_to_string(format!("{manifest}/.github/workflows/release-eggpack.yml"))
        .expect("generated release workflow readable");
    for line in release.lines() {
        if line.contains("'build'") {
            assert!(
                !line.contains("--no-default-features"),
                "release builds must ship the default feature set: {line}"
            );
        }
    }
}

#[test]
fn timeout_overrides_retain_the_shared_fetch_client() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let source = fs::read_to_string(format!("{manifest}/src/fetch/client.rs"))
        .expect("fetch client source readable");
    let method = source
        .split_once("pub fn with_timeout_ms")
        .and_then(|(_, rest)| rest.split_once("    /// Fetches").map(|(method, _)| method))
        .expect("with_timeout_ms method present");
    assert!(
        method.contains("self.client.clone()"),
        "timeout-only fetch clients must clone the shared transport"
    );
    assert!(
        !method.contains("Client::builder()"),
        "timeout-only fetch clients must not rebuild transport state"
    );
    assert!(
        source.contains("TimeoutOverrideMode::Widened => build_transport_client"),
        "longer timeout overrides must use the widened transport construction path"
    );
    assert!(
        source.contains("requested_timeout_ms <= base_timeout_ms"),
        "timeout reuse boundary must include equal and shorter overrides"
    );
}

#[test]
fn fetch_timeout_paths_use_effective_limits_for_request_and_validation() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let source = fs::read_to_string(format!("{manifest}/src/fetch/client.rs"))
        .expect("fetch client source readable");
    let fetch = source
        .split_once("pub async fn fetch(")
        .and_then(|(_, rest)| {
            rest.split_once("pub async fn fetch_conditional(")
                .map(|(body, _)| body)
        })
        .expect("fetch method present");
    let conditional = source
        .split_once("pub async fn fetch_conditional(")
        .map(|(_, body)| body)
        .expect("conditional fetch method present");
    for (name, method) in [("fetch", fetch), ("fetch_conditional", conditional)] {
        assert!(
            method
                .contains("validate_fetch_target_with_resolved_addrs(&current_url, &self.limits)"),
            "{name} must validate using effective fetch limits"
        );
        assert!(
            method.contains("timeout(client_timeout(self.limits.timeout_ms))"),
            "{name} must apply the effective request timeout"
        );
        assert!(
            method
                .contains("validate_fetch_target_with_resolved_addrs(&redirect_url, &self.limits)"),
            "{name} must revalidate redirects with effective fetch limits"
        );
    }
}

#[test]
fn html_scrape_engines_use_automatic_decompression() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let affected = [
        "src/meta/engines/brave.rs",
        "src/meta/engines/duckduckgo.rs",
        "src/meta/engines/mojeek.rs",
        "src/meta/engines/searxng.rs",
        "src/meta/engines/startpage.rs",
        "src/meta/engines/yahoo.rs",
    ];
    for rel in affected {
        let source = fs::read_to_string(format!("{manifest}/{rel}")).expect("readable");
        let non_test = strip_test_code(&source);
        assert!(
            !non_test.contains(".decompress(false)"),
            "{rel} must use eggfetch automatic gzip/Brotli decompression; the issue-#24 identity workaround was retired with eggfetch-core 0.2.0"
        );
        assert!(
            non_test.contains("engine_timeout("),
            "{rel} must retain explicit total deadline alongside automatic decompression"
        );
        assert!(
            non_test.contains("read_bounded_body(") || non_test.contains("read_search_body("),
            "{rel} must retain streaming byte cap alongside automatic decompression"
        );
    }
    let json_api = [
        "src/meta/engines/brave_api.rs",
        "src/meta/engines/exa.rs",
        "src/meta/engines/tavily.rs",
        "src/meta/engines/firecrawl_developer.rs",
        "src/meta/engines/osv.rs",
        "src/meta/engines/openalex.rs",
        "src/meta/engines/crossref.rs",
        "src/meta/engines/semantic_scholar.rs",
        "src/meta/engines/sourcegraph.rs",
    ];
    for rel in json_api {
        let source = fs::read_to_string(format!("{manifest}/{rel}")).expect("readable");
        let non_test = strip_test_code(&source);
        assert!(
            !non_test.contains(".decompress(false)"),
            "{rel} must retain automatic decompression"
        );
    }
    let unrelated = [
        "src/fetch/client.rs",
        "src/update.rs",
        "src/startup.rs",
        "src/integrations/common.rs",
    ];
    for rel in unrelated {
        let source = fs::read_to_string(format!("{manifest}/{rel}")).expect("readable");
        let non_test = strip_test_code(&source);
        assert!(
            !non_test.contains(".decompress(false)"),
            "{rel} must not disable automatic decompression without a deterministic regression"
        );
    }
}

#[test]
fn egress_route_stays_out_of_dynamic_fetch() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let source = fs::read_to_string(format!("{manifest}/src/fetch/client.rs")).expect("readable");
    let non_test = strip_test_code(&source);
    for forbidden in [
        "egress",
        "EggressDialer",
        "apply_route",
        "OutboundConnector",
        ".dialer(",
        "resolved_addresses",
    ] {
        if forbidden == "resolved_addresses" {
            assert!(
                non_test.contains(forbidden),
                "fetch/client.rs must retain resolved-address pinning for dynamic targets"
            );
            continue;
        }
        assert!(
            !non_test.contains(forbidden),
            "fetch/client.rs must not use egress routing `{forbidden}`; dynamic SSRF-pinned targets stay direct (phase 25 outcome B)"
        );
    }
}

#[test]
fn egress_route_stays_out_of_loopback_paths() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    for rel in [
        "src/startup.rs",
        "src/integrations/common.rs",
        "src/update.rs",
        "src/meta/forge_adapter/mod.rs",
        "src/meta/forge_adapter/policy.rs",
        "src/meta/forge_adapter/budget.rs",
        "src/meta/forge_adapter/github.rs",
        "src/meta/forge_adapter/gitlab.rs",
        "src/meta/forge_adapter/gitea.rs",
        "src/meta/forge_adapter/urls.rs",
        "src/meta/package_resolver.rs",
        "src/mcp/http.rs",
    ] {
        let source = fs::read_to_string(format!("{manifest}/{rel}")).expect("readable");
        let non_test = strip_test_code(&source);
        for forbidden in ["egress", "EggressDialer", "OutboundConnector", ".dialer("] {
            assert!(
                !non_test.contains(forbidden),
                "{rel} must not use egress routing `{forbidden}`; loopback health stays direct"
            );
        }
    }
}

#[test]
fn egress_route_stays_out_of_browser_paths() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let browser_dir = format!("{manifest}/src/fetch/browser");
    let entries = fs::read_dir(&browser_dir).expect("browser dir readable");
    for entry in entries {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let source = fs::read_to_string(&path).expect("readable");
        let non_test = strip_test_code(&source);
        for forbidden in ["egress", "EggressDialer", "OutboundConnector", ".dialer("] {
            assert!(
                !non_test.contains(forbidden),
                "{} must not use egress routing `{forbidden}`; browser traffic stays direct",
                path.display()
            );
        }
    }
}

#[test]
fn egress_feature_budget_stays_bounded() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let cargo = fs::read_to_string(format!("{manifest}/Cargo.toml")).expect("readable");
    assert!(
        cargo.contains("egress = [\"dep:eggress-outbound\", \"dep:eggress-uri\", \"dep:eggress-core\"]")
            || cargo.contains("egress = [\"dep:eggress-outbound\", \"dep:eggress-uri\"]")
            || cargo.contains("egress = [\"dep:eggress-uri\", \"dep:eggress-outbound\"]"),
        "Cargo.toml must declare a single `egress` feature over eggress-outbound + eggress-uri (+ eggress-core for the stream type)"
    );
    assert!(
        cargo.contains("eggress-outbound = { version = \"=1.0.12\""),
        "egress must pin published eggress-outbound 1.0.12"
    );
    assert!(
        cargo.contains("eggress-uri = { version = \"=1.0.12\""),
        "egress must pin published eggress-uri 1.0.12"
    );
    assert!(
        cargo.contains("eggress-core = { version = \"=1.0.12\""),
        "egress must pin published eggress-core 1.0.12"
    );
    assert!(
        cargo.contains("eggress-outbound = { version = \"=1.0.12\", default-features = false"),
        "eggress-outbound must use default-features = false"
    );
    for forbidden in [
        "eggress-embed",
        "eggress-runtime",
        "eggress-server",
        "eggress-admin",
        "pproxy-compat",
        "pproxy-legacy",
        "legacy-crypto",
        "insecure-tls",
        "russh",
        "eggress-transport-ssh",
        "eggress-transport-quic",
        "eggress-udp",
        "native-tls",
        "openssl",
    ] {
        assert!(
            !cargo.contains(forbidden),
            "Cargo.toml must not enable eggress `{forbidden}` in the phase 25 base profile"
        );
    }
    let dev_start = cargo
        .find("[dev-dependencies]")
        .expect("dev-dependencies section present");
    let (normal_section, dev_section) = cargo.split_at(dev_start);
    for tool in ["rustls", "tokio-rustls", "rcgen"] {
        assert!(
            !normal_section.lines().any(|l| {
                let t = l.trim_start();
                t.starts_with(&format!("{tool} ")) || t.starts_with(&format!("{tool}="))
            }),
            "test-only TLS tooling `{tool}` must live under [dev-dependencies], never in normal dependencies"
        );
        assert!(
            dev_section.contains(tool),
            "test-only TLS tooling `{tool}` must be declared under [dev-dependencies]"
        );
    }
    for line in normal_section.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("eggress-") {
            assert!(
                line.contains("optional = true"),
                "eggress crate `{line}` must be optional in normal dependencies"
            );
        }
    }
    let default_line = cargo
        .lines()
        .find(|l| l.trim_start().starts_with("default ="))
        .expect("default features present");
    assert!(
        !default_line.contains("egress"),
        "default build must not enable egress: {default_line}"
    );
}

fn contains_closed_range_shorthand(text: &str) -> bool {
    text.lines().any(|line| {
        let low = line.to_ascii_lowercase();
        low.contains("m001-m005") && low.contains("closed")
    })
}

#[test]
fn planning_status_consistency_no_closed_range_shorthand() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let roadmap = fs::read_to_string(format!(
        "{manifest}/plans/subsystems/repository-hardening-roadmap.md"
    ))
    .expect("readable");
    let registry = fs::read_to_string(format!("{manifest}/plans/registry.md")).expect("readable");
    let overview = fs::read_to_string(format!(
        "{manifest}/plans/implementation/repository-hardening/000-overview-and-sequencing.md"
    ))
    .expect("readable");
    assert!(roadmap.contains("| M001") && roadmap.contains("| M007"));
    assert!(overview.contains("| M001") && overview.contains("| M007"));
    assert!(
        !contains_closed_range_shorthand(&roadmap),
        "roadmap must not claim M001-M005 closed"
    );
    assert!(
        !contains_closed_range_shorthand(&overview),
        "overview must not claim M001-M005 closed"
    );
    for line in registry.lines() {
        if line.to_ascii_lowercase().contains("hardening")
            && line.to_ascii_lowercase().contains("m001-m005")
            && line.to_ascii_lowercase().contains("closed")
        {
            panic!("registry hardening row must not claim M001-M005 closed: {line}");
        }
    }
    let bad = "Summary: M001-M005 closed\n| M002 | conditionally closed |\n";
    assert!(contains_closed_range_shorthand(bad));
    let good = "M001 closed via M007/M010\nM002 closed by M009\nM007 closed by M010\n";
    assert!(!contains_closed_range_shorthand(good));
    for (name, text) in [("roadmap", &roadmap), ("overview", &overview)] {
        for (mid, want) in [
            ("M001", "closed"),
            ("M002", "closed"),
            ("M006", "superseded"),
            ("M007", "closed"),
        ] {
            let row = text
                .lines()
                .find(|l| l.contains(mid) && l.trim_start().starts_with('|'))
                .unwrap_or_else(|| panic!("{name} missing row {mid}"));
            assert!(
                row.to_ascii_lowercase().contains(want),
                "{name} {mid} row must contain '{want}': {row}"
            );
        }
    }
}

/// Production code of an engine module: everything before its trailing
/// `#[cfg(test)]` block.
///
/// The generic comment/string strippers in this file blank the remainder of a
/// line when a string literal contains `//` (every URL in these engines), which
/// unbalances braces and defeats module stripping. Engine modules keep their
/// tests last, so cutting at the first line-initial `#[cfg(test)]` is exact and
/// keeps string literals intact for token assertions.
fn engine_production_source(path: &str) -> String {
    let source = read_source(path);
    let cut = source.find("\n#[cfg(test)]").unwrap_or(source.len());
    source[..cut].to_string()
}

#[test]
fn kagi_engine_never_targets_the_legacy_v0_endpoint() {
    let production = engine_production_source("src/meta/engines/kagi.rs");
    assert!(
        production.contains("https://kagi.com/api/v1"),
        "the engine must pin the current v1 base URL"
    );
    for legacy in [
        "kagi.com/api/search",
        "kagi.com/api/v0",
        "api/v0",
        "kagi.com/api?",
    ] {
        assert!(
            !production.contains(legacy),
            "legacy Kagi endpoint fragment must not exist in the engine: {legacy}"
        );
    }
    assert!(
        production.contains("format!(\"{}/search\""),
        "the v1 request path must be the documented /search suffix of the pinned base URL"
    );
    for file in [
        "docs/provider-setup.md",
        "docs/config.md",
        "docs/codegg-integration.md",
    ] {
        let text = read_source(file);
        assert!(
            !text.contains("kagi.com/api/search"),
            "{file} must never document the legacy Kagi v0 endpoint"
        );
    }
}

#[test]
fn serpapi_engine_never_buys_extra_verticals_or_modes() {
    let production = engine_production_source("src/meta/engines/serpapi.rs");
    for forbidden in [
        "\"tbm\"",
        "\"async\"",
        "\"no_cache\"",
        "\"zero_trace\"",
        "\"json_restrictor\"",
        "\"num\"",
        "\"tbs\"",
    ] {
        assert!(
            !production.contains(forbidden),
            "serpapi must not request extra verticals, experimental modes, or guessed parameters: {forbidden}"
        );
    }
    assert!(
        production.contains("read_bounded_body"),
        "provider bodies must stay bounded"
    );
    assert!(
        production.contains("(\"engine\".to_string(), \"google\".to_string())"),
        "the Google engine must be pinned explicitly rather than left to an upstream default"
    );
    assert!(
        production.contains("api_key"),
        "the documented SerpAPI credential parameter must still be sent"
    );
}

#[test]
fn kagi_engine_never_requests_billed_extras() {
    let production = engine_production_source("src/meta/engines/kagi.rs");
    for forbidden in [
        "\"extract\"",
        "\"personalizations\"",
        "\"format\"",
        "\"api_key\"",
    ] {
        assert!(
            !production.contains(forbidden),
            "kagi requests must stay minimal and credential-free: {forbidden}"
        );
    }
    assert!(production.contains("read_bounded_body"));
    assert!(
        production.contains("Bearer {api_key}"),
        "the documented v1 bearer scheme must be used"
    );
    assert!(
        production.contains("workflow: \"search\"") || production.contains("workflow: \"search\","),
        "the search workflow must be pinned explicitly"
    );
}

#[test]
fn windows_startup_portability_stays_total() {
    let startup = read_source("src/startup.rs");
    let production = strip_test_code(&startup);
    assert!(
        production.contains("process_start_token(std::process::id())"),
        "PID-record creation must go through the total process-token seam"
    );
    for owned in [
        "#[cfg(target_os = \"linux\")]\nfn process_start_token",
        "#[cfg(target_os = \"macos\")]\nfn process_start_token",
        "#[cfg(not(any(target_os = \"linux\", target_os = \"macos\")))]\nfn process_start_token",
    ] {
        assert!(
            production.contains(owned),
            "startup must define every process-token owner explicitly: {owned}"
        );
    }
    assert!(
        production.contains("None") && production.contains("fn process_start_token(_pid: u32)"),
        "unsupported targets must return an explicit unsupported token"
    );
    for branch in [
        "#[cfg(target_os = \"linux\")]\n    {\n        let current = match fs::canonicalize(format!(\"/proc/{}/exe\"",
        "#[cfg(target_os = \"macos\")]\n    {",
        "#[cfg(not(any(target_os = \"linux\", target_os = \"macos\")))]\n    {",
    ] {
        assert!(
            production.contains(branch),
            "process ownership must keep explicit per-OS branches: {branch}"
        );
    }
    assert!(
        production.contains("!record.start_token.is_empty()"),
        "empty tokens must never authorize process ownership"
    );
    for branch in [
        "#[cfg(windows)]",
        "#[cfg(target_os = \"macos\")]",
        "#[cfg(target_os = \"linux\")]",
        "#[cfg(all(unix, not(target_os = \"macos\"), not(target_os = \"linux\")))]",
        "#[cfg(not(any(unix, windows)))]",
    ] {
        assert!(
            production.contains(branch),
            "platform_info must keep mutually exclusive cfg branches: {branch}"
        );
    }
    assert!(
        production.contains("#[cfg(not(any(unix, windows)))]"),
        "platform_info must keep the Windows-exclusive fallback"
    );
    let platform_start = production
        .find("pub fn platform_info()")
        .expect("platform_info present");
    let platform_section =
        &production[platform_start..(platform_start + 2000).min(production.len())];
    assert!(
        !platform_section.contains("#[cfg(not(unix))]"),
        "platform_info must not compile a generic non-Unix fallback alongside the Windows branch"
    );
    let safe_open = strip_test_code(&read_source("src/meta/safe_open.rs"));
    assert!(
        safe_open.contains("#[cfg(unix)]\nuse std::ffi::CString;"),
        "Unix-only FFI imports must stay cfg-gated"
    );
    let update = strip_test_code(&read_source("src/update.rs"));
    assert!(
        update.contains("#[cfg(not(unix))]") && update.contains("let _ = path;"),
        "non-Unix executable-permission helper must stay explicit"
    );
}

#[test]
fn repo_search_local_only_uses_explicit_remote_execution_authority() {
    let tool_source = strip_test_code(&read_source("src/mcp/tools/repo_search.rs"));
    let adapter_source = strip_test_code(&read_source("src/meta/adapter/repo.rs"));
    assert!(
        tool_source.contains("repo_search_with_remote_execution")
            && tool_source.contains("RepoRemoteExecution::Denied"),
        "Mode-Off repo_search must pass explicit remote-denied authority to the adapter"
    );
    let package_start = adapter_source
        .find("let package_resolution = if let Some(coord) = req.package_coordinate()")
        .expect("package resolution path not found");
    let package_end = adapter_source[package_start..]
        .find("// In exact-error mode")
        .expect("package resolution end not found")
        + package_start;
    let package_path = &adapter_source[package_start..package_end];
    assert!(
        package_path.contains("RepoRemoteExecution::Denied")
            && package_path.contains("skipped by local-only execution policy"),
        "package resolution must be explicitly skipped under local-only authority"
    );
    assert!(
        adapter_source.contains("RepoRemoteExecution::Denied => (Vec::new(), Vec::new())"),
        "remote-denied repo dispatch must select no engines without empty-provider auto-selection"
    );
    assert!(
        adapter_source.contains("if remote_execution == super::RepoRemoteExecution::Denied")
            && adapter_source.contains("Advisory lookup skipped by local-only execution policy"),
        "package advisory lookup must remain behind the same execution authority"
    );
}

fn pdf_inflation_violations(source: &str) -> Vec<&'static str> {
    let non_test = strip_test_code(source);
    let mut violations = Vec::new();
    if non_test.contains("decompressed_content") {
        violations.push("decompressed_content");
    }
    if non_test.contains(".decompress(") {
        violations.push(".decompress(");
    }
    violations
}

#[test]
fn pdf_inflation_enters_only_through_the_bounded_scanner() {
    let source = read_source("src/fetch/pdf.rs");
    let violations = pdf_inflation_violations(&source);
    assert!(
        violations.is_empty(),
        "src/fetch/pdf.rs (non-test) contains unbounded inflation {violations:?}; inflation must enter through src/fetch/pdf_stream.rs::scan_stream_budget"
    );
    let non_test = strip_test_code(&source);
    assert!(
        non_test.contains("scan_stream_budget("),
        "extract_pdf_text must run the bounded stream scan before parsing"
    );

    let scanner = read_source("src/fetch/pdf_stream.rs");
    assert!(
        scanner.contains("pub fn scan_stream_budget("),
        "the bounded scanner must expose scan_stream_budget"
    );

    assert_eq!(
        pdf_inflation_violations("fn f() { let _ = stream.decompressed_content(); }"),
        vec!["decompressed_content"]
    );
    assert_eq!(
        pdf_inflation_violations("fn f() { stream.decompress()?; }"),
        vec![".decompress("]
    );
    assert!(pdf_inflation_violations(
        "#[cfg(test)]\nmod tests {\n    fn f() { stream.decompress()?; }\n}\nfn g() {}\n"
    )
    .is_empty());
    assert!(
        pdf_inflation_violations("fn f() { let _ = scan_stream_budget(bytes, 1); }").is_empty()
    );
}

#[test]
fn no_retired_replay_cursor_in_mcp_tree_or_docs() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let mcp_root = format!("{manifest}/src/mcp");
    let mut checked = 0usize;
    for path in production_rust_files() {
        if !path.to_string_lossy().starts_with(&mcp_root) {
            continue;
        }
        let rel = path
            .strip_prefix(manifest)
            .expect("under manifest")
            .to_string_lossy()
            .trim_start_matches('/')
            .to_string();
        let source = std::fs::read_to_string(&path).expect("readable");
        assert!(
            !source.contains("cursor"),
            "{rel} still mentions the retired replay cursor"
        );
        checked += 1;
    }
    assert!(
        checked >= 20,
        "the src/mcp walk must not be vacuous, checked {checked} files"
    );

    for file in [
        "docs/config.md",
        "docs/tool-matrix.md",
        "docs/codegg-integration.md",
        "architecture/mcp.md",
        "architecture/codegg-contract.md",
        "skills/eggsearch-mcp/SKILL.md",
        "tests/fixtures/tool_surface/README.md",
    ] {
        let text = read_source(file);
        for token in ["next_cursor", "cursor_status"] {
            assert!(
                !text.contains(token),
                "{file} still documents the retired replay token `{token}`"
            );
        }
    }
}
#[test]
fn fetch_layer_never_imports_the_challenge_solver() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let mut checked = 0usize;
    for path in production_rust_files() {
        let rel = path
            .strip_prefix(manifest)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        if !rel.starts_with("src/fetch/") {
            continue;
        }
        checked += 1;
        let source = fs::read_to_string(&path).expect("readable");
        let clean = production_code_clean(&source);
        for forbidden in [
            "challenge_replay",
            "crate::meta",
            "anubis::",
            "altcha::",
            "solve_and_verify",
        ] {
            assert!(
                !clean.contains(forbidden),
                "{rel} must not reference the challenge solver (`{forbidden}`); the fetch \
                 layer detects and marks a challenge page and never solves one"
            );
        }
    }
    assert!(
        checked >= 20,
        "the src/fetch walk must not be vacuous, checked {checked} files"
    );
}

#[test]
fn challenge_solve_orchestration_has_one_owner() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let mut checked = 0usize;
    for path in production_rust_files() {
        let rel = path
            .strip_prefix(manifest)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        if !rel.starts_with("src/mcp/") && !rel.starts_with("src/commands/") {
            continue;
        }
        checked += 1;
        let source = fs::read_to_string(&path).expect("readable");
        let clean = production_code_clean(&source);
        for forbidden in ["solve_and_verify", "anubis::", "altcha::"] {
            assert!(
                !clean.contains(forbidden),
                "{rel} must not call the challenge solver (`{forbidden}`); the shared \
                 module in src/challenge_replay/ owns the solve and replay sequence"
            );
        }
    }
    assert!(
        checked >= 20,
        "the src/mcp and src/commands walk must not be vacuous, checked {checked} files"
    );

    for path in production_rust_files() {
        let rel = path
            .strip_prefix(manifest)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        if !rel.starts_with("src/meta/") {
            continue;
        }
        let source = fs::read_to_string(&path).expect("readable");
        assert!(
            !production_code_clean(&source).contains("challenge_replay"),
            "{rel} must not depend on the shared replay module; the solver owns the \
             engine side and the shared module depends on it, never the reverse"
        );
    }

    let shared = read_source("src/challenge_replay/mod.rs");
    assert!(
        shared.contains("solve_and_verify"),
        "src/challenge_replay/mod.rs must own the solve call"
    );
    assert!(
        shared.contains("FETCH_LEDGER_LABEL"),
        "src/challenge_replay/mod.rs must record every fetch-path solve under one label"
    );
}

#[test]
fn altcha_fetch_solve_has_one_owner() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let mut owners = 0usize;
    for path in production_rust_files() {
        let rel = path
            .strip_prefix(manifest)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        if rel.starts_with("src/meta/") {
            continue;
        }
        let source = fs::read_to_string(&path).expect("readable");
        let clean = production_code_clean(&source);
        if rel.starts_with("src/challenge_replay/") {
            if clean.contains("solve_document_and_verify") {
                owners += 1;
            }
            continue;
        }
        for forbidden in ["solve_document_and_verify", "altcha::"] {
            assert!(
                !clean.contains(forbidden),
                "{rel} must not call the ALTCHA solver (`{forbidden}`); the shared module \
                 in src/challenge_replay/ owns the fetch-path ALTCHA solve"
            );
        }
    }
    assert_eq!(
        owners, 1,
        "exactly one file must own the fetch-path ALTCHA solve"
    );
}

#[test]
fn altcha_endpoint_derivation_is_same_origin_only() {
    let source = read_source("src/challenge_replay/altcha.rs");
    let clean = production_code_clean(&source);
    assert!(
        clean.contains("same_origin"),
        "the ALTCHA endpoint derivation must gate every published endpoint on the page origin"
    );
    assert!(
        clean.contains("BOUND_UNSUPPORTED_SCHEME"),
        "a refused ALTCHA endpoint must use the existing unsupported-scheme key"
    );
    assert!(
        clean.contains("BOUND_MALFORMED"),
        "an unusable ALTCHA publication must use the existing malformed-parameters key"
    );
    assert!(
        !clean.contains("http://"),
        "the ALTCHA derivation must not carry a hardcoded request target"
    );
    assert!(
        !clean.contains("https://"),
        "the ALTCHA derivation must not carry a hardcoded request target"
    );
}

#[test]
fn fetch_pass_cookie_cache_is_process_local_and_has_one_owner() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let mut checked = 0usize;
    let mut owners = 0usize;
    for path in production_rust_files() {
        let rel = path
            .strip_prefix(manifest)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        let source = fs::read_to_string(&path).expect("readable");
        let clean = production_code_clean(&source);
        if clean.contains("pub struct FetchPassCookieCache") {
            owners += 1;
            assert_eq!(
                rel, "src/challenge_replay/cache.rs",
                "the fetch-side pass-cookie cache must be defined in one place"
            );
        }
        if rel == "src/challenge_replay/cache.rs" {
            for forbidden in [
                "std::fs",
                "fs::write",
                "fs::create",
                "File::create",
                "OpenOptions",
                "tempfile",
                "serde",
                "Serialize",
            ] {
                assert!(
                    !clean.contains(forbidden),
                    "src/challenge_replay/cache.rs must not persist a pass cookie \
                     (`{forbidden}`); the fetch-side cache is process-local"
                );
            }
            continue;
        }
        if rel.starts_with("src/challenge_replay/") {
            continue;
        }
        for forbidden in ["fetch_pass_cookie_cache", "FetchPassCookieCache"] {
            assert!(
                !clean.contains(forbidden),
                "{rel} must not touch the fetch-side pass-cookie cache (`{forbidden}`); \
                 src/challenge_replay/ owns it"
            );
        }
        checked += 1;
    }
    assert_eq!(
        owners, 1,
        "exactly one file must define the fetch-side pass-cookie cache"
    );
    assert!(
        checked >= 20,
        "the src walk must not be vacuous, checked {checked} files"
    );

    let shared = read_source("src/challenge_replay/mod.rs");
    assert!(
        shared.contains("fetch_pass_cookie_cache"),
        "src/challenge_replay/mod.rs must own the fetch-side reuse sequence"
    );
}

#[test]
fn integration_test_helpers_are_defined_once() {
    const HELPERS: [&str; 12] = [
        "git_cmd",
        "run_git_checked",
        "setup_git_repo_with_remote",
        "repo_fetch_state",
        "state_with_engines",
        "state_with_arc_engines",
        "state_with_engines_sanitize",
        "test_cfg",
        "state_with_local_backend",
        "state_with_local_backend_sanitize",
        "state_with_local_backend_mode_off",
        "state_with_local_backend_mode_off_for_repo_map",
    ];
    let shared = read_source("tests/support/mod.rs");
    for helper in HELPERS {
        let needle = format!("fn {helper}(");
        assert_eq!(
            shared.matches(&needle).count(),
            1,
            "tests/support/mod.rs must define `{helper}` exactly once"
        );
    }
    let tests_dir = std::path::PathBuf::from(format!("{}/tests", env!("CARGO_MANIFEST_DIR")));
    let shared_path = tests_dir.join("support").join("mod.rs");
    let mut directories = vec![tests_dir.clone()];
    let mut test_sources = Vec::new();
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(directory).expect("tests directory") {
            let entry = entry.expect("tests entry");
            let path = entry.path();
            let file_type = entry.file_type().expect("tests entry type");
            if file_type.is_dir() {
                directories.push(path);
            } else if file_type.is_file()
                && path.extension().and_then(|ext| ext.to_str()) == Some("rs")
                && path != shared_path
            {
                test_sources.push(path);
            }
        }
    }
    let checked = test_sources.len();
    for path in test_sources {
        let name = path
            .strip_prefix(&tests_dir)
            .expect("test source path")
            .display()
            .to_string();
        let source = fs::read_to_string(&path).expect("read test source");
        for helper in HELPERS {
            let needle = format!("fn {helper}(");
            assert_eq!(
                source.matches(&needle).count(),
                0,
                "tests/{name} must import `{helper}` from tests/support/mod.rs instead of defining it"
            );
        }
    }
    assert!(
        checked >= 40,
        "the tests walk must not be vacuous, checked {checked} files"
    );
}

#[test]
fn site_map_empty_state_documentation_matches_code() {
    let source = read_source("src/fetch/site_map.rs");
    let warning_source = read_source("src/mcp/tools/batch_fetch_item.rs");
    let docs = read_source("docs/tool-matrix.md");
    for (variant, reason) in [
        ("NoLinksFound", "no_links_found"),
        ("AllLinksCrossOrigin", "all_links_cross_origin"),
        ("SitemapEmpty", "sitemap_empty"),
        ("EntryUnavailable", "entry_unavailable"),
        ("ParseBreak", "parse_break"),
        ("SitemapFormatUnsupported", "sitemap_format_unsupported"),
    ] {
        assert!(
            source.contains(&format!("{variant},")),
            "src/fetch/site_map.rs must define the `{variant}` empty-state reason"
        );
        assert!(
            warning_source.contains(&format!("SiteMapEmptyStateReason::{variant}")),
            "src/mcp/tools/batch_fetch_item.rs must map `{variant}` to a warning"
        );
        assert!(
            warning_source.contains(&format!("\"site_map_{reason}:")),
            "src/mcp/tools/batch_fetch_item.rs must emit the `site_map_{reason}:` warning"
        );
        assert!(
            docs.contains(&format!("`{reason}`")),
            "docs/tool-matrix.md must list the `{reason}` site-map empty state"
        );
    }
    assert!(
        docs.contains("with `site_map_<reason>:` warnings"),
        "docs/tool-matrix.md must describe the site-map warning prefix"
    );
}

#[test]
fn knowledge_brief_empty_state_documentation_matches_code() {
    let source = read_source("src/meta/knowledge_delta/plan.rs");
    let docs = read_source("docs/tool-matrix.md");
    for (variant, reason) in [
        ("NoCutoffResolved", "no_cutoff_resolved"),
        ("RetrievalFailed", "retrieval_failed"),
        ("RetrievalDeadlineExhausted", "retrieval_deadline_exhausted"),
        ("NoSelectedSources", "no_selected_sources"),
        ("NoDatedSources", "no_dated_sources"),
        (
            "AllSourcesAtOrBeforeCutoff",
            "all_sources_at_or_before_cutoff",
        ),
        ("NoMatchingIndexHits", "no_matching_index_hits"),
        ("IndexNotSeeded", "index_not_seeded"),
        ("IndexStale", "index_stale"),
        ("IndexDisabled", "index_disabled"),
        ("DeltasEmitted", "deltas_emitted"),
    ] {
        assert!(
            source.contains(&format!("Self::{variant} => \"{reason}\"")),
            "src/meta/knowledge_delta/plan.rs must map `{variant}` to `{reason}`"
        );
        assert!(
            docs.contains(&format!("`{reason}`")),
            "docs/tool-matrix.md must list the `{reason}` knowledge-brief empty state"
        );
    }
    assert!(
        docs.contains(
            "Each non-emitting reason also appears as a `knowledge_brief_<reason>: ...` warning"
        ),
        "docs/tool-matrix.md must describe the knowledge-brief warning prefix"
    );
}

#[test]
fn tool_matrix_qualifies_knowledge_brief_timestamp_warning_with_live_retrieval() {
    let docs = read_source("docs/tool-matrix.md");
    let rows: Vec<&str> = docs
        .lines()
        .filter(|line| {
            line.strip_prefix("|")
                .and_then(|rest| rest.split('|').next())
                .is_some_and(|cell| cell.trim() == "`knowledge_brief`")
        })
        .collect();
    assert_eq!(
        rows.len(),
        1,
        "docs/tool-matrix.md must carry exactly one `knowledge_brief` table row"
    );
    let row = rows[0];
    assert!(
        row.contains(
            "When a live retrieval phase ran with a resolved cutoff and no selected provider advertising `result_timestamps`"
        ),
        "the knowledge_brief row must qualify the no-timestamp warning with live retrieval, a resolved cutoff, and no timestamp-capable provider"
    );
    assert!(
        row.contains("emits `knowledge_brief_cutoff_unverifiable_no_timestamp_providers: ...`"),
        "the knowledge_brief row must name the no-timestamp warning"
    );
    assert!(
        row.contains("an index-only read emits no such warning"),
        "the knowledge_brief row must state that an index-only read emits no timestamp warning"
    );
    assert!(
        !row.contains(
            "A resolved cutoff with no selected provider advertising `result_timestamps` emits `knowledge_brief_cutoff_unverifiable_no_timestamp_providers"
        ),
        "the knowledge_brief row must not state the no-timestamp warning unconditionally"
    );
}

#[test]
fn tool_matrix_names_every_cutoff_basis_value() {
    let source = read_source("src/core/knowledge_delta.rs");
    let docs = read_source("docs/tool-matrix.md");
    assert!(
        source.contains("pub enum CutoffBasis {"),
        "src/core/knowledge_delta.rs must declare `CutoffBasis`"
    );
    let serde_policy = source
        .split("pub enum CutoffBasis {")
        .next()
        .and_then(|head| head.rsplit_once("#[serde("))
        .map(|(_, tail)| tail)
        .unwrap_or_default();
    assert!(
        serde_policy.starts_with("rename_all = \"snake_case\")]"),
        "src/core/knowledge_delta.rs must keep `CutoffBasis` serialized in snake_case: {serde_policy}"
    );
    let implementation = source
        .split("impl CutoffBasis {")
        .nth(1)
        .unwrap_or_else(|| panic!("src/core/knowledge_delta.rs must define `impl CutoffBasis`"));
    let mapping = implementation
        .split("pub fn as_str(self) -> &'static str {")
        .nth(1)
        .unwrap_or_else(|| panic!("`impl CutoffBasis` must define `as_str`"));
    let values = mapping
        .lines()
        .take_while(|line| line.trim() != "}")
        .filter_map(|line| {
            let arm = line.trim().strip_prefix("Self::")?;
            let (_, value) = arm.split_once(" => \"")?;
            Some(value.strip_suffix("\",")?.to_owned())
        })
        .collect::<Vec<_>>();
    assert_eq!(
        values.len(),
        3,
        "expected 3 code-derived cutoff basis values"
    );
    let value_set = values.iter().map(String::as_str).collect::<BTreeSet<_>>();
    assert_eq!(
        value_set.len(),
        values.len(),
        "duplicate code-derived cutoff basis value"
    );
    let start = docs
        .find("cutoff_basis")
        .unwrap_or_else(|| panic!("docs/tool-matrix.md must document the `cutoff_basis` field"));
    let window = &docs[start..];
    let end = window.find(". ").unwrap_or(window.len());
    let sentence = &window[..end];
    for value in value_set {
        assert!(
            sentence.contains(value),
            "docs/tool-matrix.md must name the `{value}` cutoff basis beside `cutoff_basis`: {sentence}"
        );
    }
}

fn snake_case_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (index, ch) in name.chars().enumerate() {
        if index > 0 && ch.is_uppercase() {
            out.push('_');
        }
        out.extend(ch.to_lowercase());
    }
    out
}

#[test]
fn tool_matrix_names_every_kev_status_value() {
    let source = read_source("src/core/security.rs");
    let docs = read_source("docs/tool-matrix.md");
    let workflows = read_source("docs/agent-workflows.md");
    assert!(
        source.contains("pub enum KevStatus {"),
        "src/core/security.rs must declare `KevStatus`"
    );
    let body = source
        .split("pub enum KevStatus {")
        .nth(1)
        .unwrap_or_else(|| panic!("src/core/security.rs must declare `KevStatus`"));
    let variants = body
        .lines()
        .take_while(|line| !line.trim_start().starts_with('}'))
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with('#') {
                return None;
            }
            let name = trimmed.strip_suffix(',')?;
            if name.is_empty() || !name.chars().all(|ch| ch.is_ascii_alphanumeric()) {
                return None;
            }
            Some(name.to_owned())
        })
        .collect::<Vec<_>>();
    assert_eq!(
        variants.len(),
        4,
        "expected 4 code-derived KEV status values, found {variants:?}"
    );
    let derived = variants
        .iter()
        .map(|name| snake_case_name(name))
        .collect::<BTreeSet<_>>();
    let serialized = [
        KevStatus::NotRequested,
        KevStatus::NoCveIdentifier,
        KevStatus::LookupNotRun,
        KevStatus::LookupFailed,
    ]
    .iter()
    .map(|value| {
        serde_json::to_value(value)
            .expect("a KEV status must serialize")
            .as_str()
            .expect("a KEV status must serialize as a string")
            .to_owned()
    })
    .collect::<BTreeSet<_>>();
    assert_eq!(
        derived, serialized,
        "the source-derived KEV status vocabulary must match the serialized vocabulary"
    );
    let start = docs
        .find("kev_status")
        .unwrap_or_else(|| panic!("docs/tool-matrix.md must document the `kev_status` field"));
    let window = &docs[start..];
    let end = window.find(". ").unwrap_or(window.len());
    let sentence = &window[..end];
    for value in &derived {
        assert!(
            sentence.contains(value.as_str()),
            "docs/tool-matrix.md must name the `{value}` KEV status beside `kev_status`: {sentence}"
        );
        assert!(
            workflows.contains(&format!("`{value}`")),
            "docs/agent-workflows.md must name the `{value}` KEV status"
        );
    }
}

#[test]
fn knowledge_brief_empty_state_vocabulary_matches_code() {
    let source = read_source("src/meta/knowledge_delta/plan.rs");
    let architecture = read_source("architecture/evidence-workflow.md");
    let tool_matrix = read_source("docs/tool-matrix.md");
    let config = read_source("docs/config.md");
    let mapping = source
        .split("pub fn as_str(self) -> &'static str {")
        .nth(1)
        .unwrap_or_default();
    let reasons = mapping
        .lines()
        .take_while(|line| line.trim() != "}")
        .filter_map(|line| {
            let mapping = line.trim().strip_prefix("Self::")?;
            Some(
                mapping
                    .split_once(" => \"")?
                    .1
                    .strip_suffix("\",")?
                    .to_owned(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(reasons.len(), 11, "expected 11 code-derived empty states");
    let reason_set = reasons.iter().map(String::as_str).collect::<BTreeSet<_>>();
    assert_eq!(
        reason_set.len(),
        reasons.len(),
        "duplicate code-derived empty state"
    );
    let index_names = [
        "index_not_seeded",
        "index_stale",
        "index_disabled",
        "no_matching_index_hits",
    ];
    let live_names = [
        "no_cutoff_resolved",
        "retrieval_failed",
        "retrieval_deadline_exhausted",
        "no_selected_sources",
        "no_dated_sources",
        "all_sources_at_or_before_cutoff",
        "deltas_emitted",
    ];
    let index = reasons
        .iter()
        .map(String::as_str)
        .filter(|reason| index_names.contains(reason))
        .collect::<BTreeSet<_>>();
    let live = reasons
        .iter()
        .map(String::as_str)
        .filter(|reason| !index_names.contains(reason))
        .collect::<BTreeSet<_>>();
    assert_eq!(
        (index.len(), live.len()),
        (4, 7),
        "index/live empty-state group sizes changed"
    );
    assert!(
        index_names.iter().all(|reason| index.contains(reason)),
        "index reason classification changed"
    );
    assert!(
        live_names.iter().all(|reason| live.contains(reason)),
        "live reason classification changed"
    );
    let classified = index.union(&live).copied().collect::<BTreeSet<_>>();
    assert_eq!(
        classified, reason_set,
        "index and live groups must partition code vocabulary"
    );
    for reason in &reasons {
        let token = format!("`{reason}`");
        assert!(
            architecture.contains(&token),
            "architecture/evidence-workflow.md omitted `{reason}`"
        );
        assert!(
            tool_matrix.contains(&token),
            "docs/tool-matrix.md omitted `{reason}`"
        );
    }
    let normalized_config = config.split_whitespace().collect::<Vec<_>>().join(" ");
    let sentences = normalized_config.split(". ").collect::<Vec<_>>();
    for (needle, group, label) in [
        ("index_not_seeded", &index, "index"),
        ("no_cutoff_resolved", &live, "live"),
    ] {
        let sentence = sentences
            .iter()
            .find(|sentence| sentence.contains(needle))
            .copied()
            .unwrap_or_default();
        assert!(
            group
                .iter()
                .all(|reason| sentence.contains(&format!("`{reason}`"))),
            "docs/config.md {label} sentence omitted a reason"
        );
    }
}

#[test]
fn container_document_docs_match_csv_content_type_contract() {
    let docs = read_source("docs/tool-matrix.md");
    let feature_off_test = read_source("tests/documents.rs");
    let feature_on_test = read_source("tests/mcp_tools.rs");
    assert!(
        docs.contains(
            "A CSV is extracted as a container when its content type is `text/csv`, `application/csv`, `text/tab-separated-values`, or `application/tsv`, or when its content type is absent or is not a `text/*` type and the URL ends in `.csv` or `.tsv`."
        ),
        "docs/tool-matrix.md must scope CSV container extraction to the content-type rule"
    );
    assert!(
        docs.contains(
            "A CSV served under any other `text/*` content type is rendered as text, so the document keeps `kind: \"csv\"` and `parts_total: 0` with no `format` or `parts` key. The same rendered path applies in a build without the `documents` feature; in a build with the feature, `[fetch].documents_enabled = false` refuses the fetch with `document_disabled` instead."
        ),
        "docs/tool-matrix.md must describe the rendered CSV shape for a text/* content type and for the feature-off build"
    );
    assert!(
        feature_off_test.contains("#[cfg(not(feature = \"documents\"))]\n#[tokio::test]\nasync fn csv_without_the_feature_keeps_the_table_preview()")
            && feature_off_test.contains("get(\"format\").is_none()")
            && feature_off_test.contains("get(\"parts\").is_none()"),
        "tests/documents.rs must pin CSV format/parts omission when documents is disabled"
    );
    assert!(
        feature_on_test.contains("async fn csv_document_includes_detected_format_and_parts")
            && feature_on_test.contains("response[\"document\"][\"format\"], \"csv\"")
            && feature_on_test.contains("response[\"document\"][\"parts\"]"),
        "tests/mcp_tools.rs must pin CSV format and parts when documents is enabled"
    );
    assert!(
        feature_on_test
            .contains("async fn a_csv_served_as_text_plain_keeps_the_rendered_document_shape")
            && feature_on_test.contains("\"content-type\", \"text/plain; charset=utf-8\"")
            && feature_on_test
                .contains("response[\"document\"][\"parts_total\"], serde_json::json!(0)"),
        "tests/mcp_tools.rs must pin the rendered CSV shape for a text/* content type"
    );
}

#[test]
fn eggsearch_mcp_skill_response_detail_matches_tool_surface() {
    let skill = read_source("skills/eggsearch-mcp/SKILL.md");
    assert!(
        !skill
            .contains("except diagnostic-only `provider_status` accept optional `response_detail`"),
        "skills/eggsearch-mcp/SKILL.md must not exclude provider_status"
    );
    assert!(
        !skill.contains("default `diagnostic`"),
        "skills/eggsearch-mcp/SKILL.md must not claim a diagnostic default"
    );
    let workflows = read_source("docs/agent-workflows.md");
    assert!(
        !workflows.contains("All search/fetch tools except `provider_status`"),
        "docs/agent-workflows.md must not exclude provider_status"
    );
    let tool_matrix = read_source("docs/tool-matrix.md");
    for (path, content) in [
        ("skills/eggsearch-mcp/SKILL.md", skill.as_str()),
        ("docs/agent-workflows.md", workflows.as_str()),
        ("docs/tool-matrix.md", tool_matrix.as_str()),
    ] {
        assert!(
            !content
                .contains("Every tool except `knowledge_brief` accepts optional `response_detail`"),
            "{path} must not retain the blanket response_detail claim"
        );
        for required in [
            "Projecting tools except `knowledge_brief` accept optional `response_detail`",
            "(`compact`/`standard`/`brief`/`diagnostic`)",
            "the full schema profile defaults to `compact`",
            "the compact schema profile defaults to `brief`",
            "`build_evidence_bundle` accepts it but returns an identical bundle in every mode, so its resolved default is unobservable",
        ] {
            assert!(
                content.contains(required),
                "{path} must match the response_detail wording: `{required}`"
            );
        }
    }
    assert!(
        skill.contains("`provider_status` accepts it"),
        "skills/eggsearch-mcp/SKILL.md must state that provider_status accepts response_detail"
    );
}

#[test]
fn advertised_surface_figures_have_one_source_of_truth() {
    let shared = read_source("tests/support/advertised_surface.rs");
    let mut failures: Vec<String> = Vec::new();
    let expected: &[(&str, &str)] = &[
        ("SERIALIZED_FULL_ARRAY_BYTES", "37_570"),
        ("SUMMED_DEFINITION_BYTES", "37_560"),
        (
            "SERIALIZED_FULL_ARRAY_SHA256",
            "46343ca5ff9d339c012cd1d2e3cc37ea49859c4ac53da1c6d497a21310ab2716",
        ),
        ("FULL_FULL_FINGERPRINT", "cfa91044d170ebf7"),
        ("FULL_COMPACT_FINGERPRINT", "1e3afd9a8970f6e2"),
        ("COMPACT_FULL_PRESET_ARRAY_BYTES", "22_111"),
        ("FULL_ARRAY_MAX_BYTES", "37_587"),
        ("COMPACT_ARRAY_MAX_BYTES", "22_114"),
        ("SEARCH_SCHEMA_SUM_MAX_BYTES", "15_114"),
        ("SUMMED_DEFINITION_MAX_BYTES", "37_577"),
        ("M029_BASELINE_TOTAL_DEFINITION_BYTES", "78_079"),
        ("M029_BASELINE_ESTIMATED_TOKENS", "19_520"),
    ];
    for (name, value) in expected {
        if !shared.contains(&format!("pub const {name}")) {
            failures.push(format!(
                "tests/support/advertised_surface.rs must own the constant {name}"
            ));
        }
        if !shared.contains(value) {
            failures.push(format!(
                "tests/support/advertised_surface.rs must own the value {value} of {name}"
            ));
        }
    }
    let ownership: &[(&str, &[&str])] = &[
        (
            "tests/mcp_schema_slimming.rs",
            &[
                "SERIALIZED_FULL_ARRAY_BYTES",
                "SERIALIZED_FULL_ARRAY_SHA256",
                "FULL_ARRAY_MAX_BYTES",
                "COMPACT_ARRAY_MAX_BYTES",
                "SEARCH_SCHEMA_SUM_MAX_BYTES",
                "SUMMED_DEFINITION_BYTES",
                "SUMMED_DEFINITION_MAX_BYTES",
            ],
        ),
        (
            "tests/mcp_tool_contract.rs",
            &[
                "FULL_FULL_FINGERPRINT",
                "SERIALIZED_FULL_ARRAY_BYTES",
                "FULL_COMPACT_FINGERPRINT",
                "COMPACT_FULL_PRESET_ARRAY_BYTES",
            ],
        ),
        (
            "tests/tool_surface_live.rs",
            &[
                "SUMMED_DEFINITION_BYTES",
                "M029_BASELINE_TOTAL_DEFINITION_BYTES",
                "M029_BASELINE_ESTIMATED_TOKENS",
            ],
        ),
    ];
    for (site, constants) in ownership {
        let source = read_source(site);
        if !source.contains("advertised_surface::") {
            failures.push(format!(
                "{site} must read the advertised-surface figures from the shared module"
            ));
        }
        for constant in *constants {
            if !source.contains(&format!("advertised_surface::{constant}")) {
                failures.push(format!(
                    "{site} must read the shared figure advertised_surface::{constant}"
                ));
            }
        }
    }
    let forbidden: Vec<&str> = expected
        .iter()
        .map(|(_, value)| *value)
        .chain(["36_299"])
        .collect();
    for site in [
        "tests/mcp_schema_slimming.rs",
        "tests/mcp_tool_contract.rs",
        "tests/tool_surface_live.rs",
    ] {
        let source = read_source(site);
        for literal in &forbidden {
            if source.contains(literal) {
                failures.push(format!(
                    "{site} must not hard-code the advertised-surface figure {literal}; re-pin tests/support/advertised_surface.rs instead"
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "the advertised surface must have one source of truth:\n{}",
        failures.join("\n")
    );
}

#[test]
fn the_browser_version_probe_is_fork_free_and_bounded() {
    let process = read_source("src/process.rs");
    assert!(
        process.contains("run_bounded_command("),
        "src/process.rs must keep the session-preserving bounded runner for the browser launch"
    );
    assert!(
        process.contains("run_bounded_command_without_session("),
        "src/process.rs must keep the no-session bounded runner for short probes"
    );
    assert!(
        process.contains("configure_new_session"),
        "the browser launch must keep its new-session process-group kill"
    );
    assert!(
        process.contains("pub spawn_error: Option<String>"),
        "src/process.rs must carry the spawn error so a failed spawn can be named"
    );
    let discover = read_source("src/fetch/browser/discover.rs");
    assert!(
        discover.contains("run_bounded_command_without_session"),
        "the browser version probe must use the no-session bounded runner"
    );
    assert!(
        !discover.contains("run_bounded_command("),
        "the browser version probe must not use the session-preserving bounded runner"
    );
    for required in [
        "const VERSION_PROBE_TIMEOUT: Duration = Duration::from_secs(5);",
        "const VERSION_PROBE_SPAWN_ATTEMPTS: usize = 3;",
        "const VERSION_PROBE_SPAWN_RETRY_DELAY: Duration = Duration::from_millis(75);",
    ] {
        assert!(
            discover.contains(required),
            "src/fetch/browser/discover.rs must pin the probe bound: {required}"
        );
    }
}

#[test]
fn the_render_slot_prefers_full_chrome_over_the_headless_shell() {
    let discover = read_source("src/fetch/browser/discover.rs");
    let start = discover
        .find("fn render_candidates(")
        .expect("src/fetch/browser/discover.rs must define fn render_candidates");
    let body = &discover[start..];
    let full_chrome = body
        .find("headed_candidates(")
        .expect("the render slot must list the full Chrome candidates");
    let headless_shell = body
        .find("headless_shell_candidates(")
        .expect("the render slot must list the headless shell candidates");
    assert!(
        full_chrome < headless_shell,
        "ADR-0030 Decision 2 requires the full Chrome candidates before the headless shell candidates in the render slot"
    );
}

#[test]
fn the_evidence_index_pins_its_concurrency_policy() {
    let index = read_source("src/meta/knowledge_delta/index.rs");
    for required in [
        "const SQLITE_JOURNAL_MODE: &str = \"DELETE\";",
        "const SQLITE_BUSY_TIMEOUT: Duration = Duration::from_secs(5);",
        "busy_timeout(SQLITE_BUSY_TIMEOUT)",
        "\"journal_mode\", SQLITE_JOURNAL_MODE",
        "const SQLITE_BUSY_RETRY_COUNT: usize = 1;",
    ] {
        assert!(
            index.contains(required),
            "src/meta/knowledge_delta/index.rs must pin the concurrency policy: {required}"
        );
    }
}

#[test]
fn the_markdown_fragment_guard_inspects_tracked_files_only() {
    let docs_links = read_source("tests/docs_links.rs");
    assert!(
        docs_links.contains("\"ls-files\""),
        "tests/docs_links.rs must enumerate the tracked Markdown with git ls-files"
    );
    assert!(
        !docs_links.contains("SKIPPED_DIRECTORIES"),
        "tests/docs_links.rs must not keep a working-tree skip list"
    );
    assert!(
        !docs_links.contains("fn collect_markdown("),
        "tests/docs_links.rs must not walk the working tree"
    );
    let hygiene = read_source("packaging/check-repo-hygiene.sh");
    assert!(
        hygiene.contains("git -C \"$root\" ls-files"),
        "packaging/check-repo-hygiene.sh must enumerate the tracked files the same way"
    );
}

/// A function body in a source file, by its declaration.
fn function_body(source: &str, name: &str) -> String {
    let marker = format!("fn {name}");
    let start = source
        .find(&marker)
        .unwrap_or_else(|| panic!("{name} is declared"));
    let rest = &source[start..];
    let signature = rest[marker.len()..].chars().next().expect("a signature");
    assert!(
        signature == '(' || signature == '<',
        "{name} is not a function declaration"
    );
    let end = rest[1..]
        .find("\n    fn ")
        .map(|index| index + 1)
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

/// The request path resolves one tool's schema; it must not enumerate and
/// clone the whole tool inventory to do it.
#[test]
fn the_request_path_does_not_enumerate_the_tool_inventory() {
    let source = read_source("src/mcp/server.rs");
    for name in [
        "call_tool",
        "argument_rejection",
        "argument_failure",
        "argument_properties",
    ] {
        let body = function_body(&source, name);
        assert!(
            !body.contains("list_all"),
            "{name} must resolve one tool through the router's per-tool lookup, not by enumerating the whole inventory"
        );
    }
    let body = function_body(&source, "argument_properties");
    assert!(
        body.contains("tool_router.get("),
        "argument_properties must resolve the named tool through the router's per-tool lookup"
    );
}

/// Closure records that state the size of a file in the delivered tree.
///
/// The historical records state the figures that were true when the work
/// that produced them closed, and a correction never rewrites them. These
/// records state a present-tense figure for a file the correction owns, so
/// the figure has to match the tree.
const CURRENT_FIGURE_RECORDS: &[&str] = &[
    "plans/closure/mcp-tool-surface/043-status.md",
    "plans/closure/mcp-tool-surface/044-status.md",
];

/// The line counts a record states for a repository file.
fn stated_line_counts(text: &str) -> Vec<(String, usize)> {
    let verbs = [
        "is", "has", "contains", "holds", "measures", "at", "totals", "counts",
    ];
    let mut stated = Vec::new();
    for line in text.lines() {
        let segments: Vec<&str> = line.split('`').collect();
        for index in (1..segments.len()).step_by(2) {
            let path = segments[index];
            if !path.contains('/') || path.starts_with('~') {
                continue;
            }
            let Some(tail) = segments.get(index + 1) else {
                continue;
            };
            let words: Vec<&str> = tail.split_whitespace().collect();
            for position in 1..words.len() {
                if !verbs.contains(&words[position - 1]) {
                    continue;
                }
                if tail[..tail.find(words[position - 1]).unwrap_or(0)]
                    .chars()
                    .any(|character| matches!(character, '.' | ';' | ':'))
                {
                    continue;
                }
                let digits: String = words[position]
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .collect();
                if digits.is_empty() {
                    continue;
                }
                let next = words
                    .get(position + 1)
                    .copied()
                    .unwrap_or_default()
                    .trim_matches(|c: char| !c.is_ascii_alphabetic());
                if next != "lines" {
                    continue;
                }
                if let Ok(count) = digits.parse::<usize>() {
                    stated.push((path.to_string(), count));
                }
            }
        }
    }
    stated
}

/// A closure record must not state a line count for a repository file that
/// the file does not have.
#[test]
fn closure_records_state_the_line_counts_the_files_have() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for record in CURRENT_FIGURE_RECORDS {
        let record_path = root.join(record);
        let text = fs::read_to_string(&record_path)
            .unwrap_or_else(|e| panic!("failed to read {record}: {e}"));
        for (path, count) in stated_line_counts(&text) {
            let file = root.join(&path);
            if !file.is_file() {
                continue;
            }
            let actual = fs::read_to_string(&file)
                .unwrap_or_else(|e| panic!("failed to read {path}: {e}"))
                .lines()
                .count();
            assert_eq!(
                actual, count,
                "{record} states {count} lines for {path}, which has {actual}"
            );
        }
    }
}
/// The headroom sentence the correction replaced in the closure record.
///
/// `architecture/mcp.md` states the movement as three separate headrooms,
/// so a document that describes the correction must state them the same
/// way; the pre-correction sentence is a claim the delivered ceilings
/// contradict.
const PRE_CORRECTION_HEADROOM_SENTENCE: &str = "the same small headroom the previous ceilings used";

fn markdown_files_under(root: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
    let entries = std::fs::read_dir(root)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", root.display()));
    let mut directories: Vec<std::path::PathBuf> = Vec::new();
    for entry in entries {
        let entry = entry.expect("dir entry readable");
        let path = entry.path();
        if let Ok(meta) = std::fs::symlink_metadata(&path) {
            if meta.file_type().is_symlink() {
                continue;
            }
        }
        if path.is_dir() {
            directories.push(path);
        } else if path.extension().is_some_and(|extension| extension == "md") {
            files.push(path);
        }
    }
    directories.sort();
    for directory in directories.iter().rev() {
        markdown_files_under(directory, files);
    }
}

#[test]
fn no_document_repeats_the_pre_correction_headroom_sentence() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for directory in ["docs", "architecture"] {
        markdown_files_under(&root.join(directory), &mut files);
    }
    files.sort();
    let mut failures: Vec<String> = Vec::new();
    for path in &files {
        let text = fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        if text.contains(PRE_CORRECTION_HEADROOM_SENTENCE) {
            let relative = path.strip_prefix(root).unwrap_or(path);
            failures.push(format!(
                "{} repeats the pre-correction headroom sentence",
                relative.display()
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "an operator or architecture document must state the three headrooms the ceilings leave:\n{}",
        failures.join("\n")
    );
}

/// The records this guard owns: the two closure records that moved one set of
/// advertised descriptions.
const DESCRIPTION_COUNT_RECORDS: &[&str] = &[
    "plans/closure/mcp-tool-surface/043-status.md",
    "plans/closure/mcp-tool-surface/044-status.md",
];

/// A count a record states in digits or in a number word.
fn stated_count(word: &str) -> Option<usize> {
    let cleaned = word.trim_matches(|character: char| !character.is_ascii_alphanumeric());
    if let Ok(value) = cleaned.parse::<usize>() {
        return Some(value);
    }
    let words = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    words
        .iter()
        .position(|number| *number == cleaned.to_ascii_lowercase())
}

/// Every count a record states immediately before a phrase.
fn stated_counts_before(text: &str, phrase: &str) -> Vec<usize> {
    let mut counts = Vec::new();
    let mut rest = text;
    while let Some(index) = rest.find(phrase) {
        if let Some(word) = rest[..index].split_whitespace().next_back() {
            if let Some(count) = stated_count(word) {
                counts.push(count);
            }
        }
        rest = &rest[index + phrase.len()..];
    }
    counts
}

/// The data rows of the first Markdown table in a record's defect section.
fn defect_table_rows(text: &str) -> Option<usize> {
    let section = text.split("## Defect").nth(1)?;
    let section = section.split("\n## ").next().unwrap_or(section);
    let table: Vec<&str> = section
        .lines()
        .skip_while(|line| !line.trim_start().starts_with('|'))
        .take_while(|line| line.trim_start().starts_with('|'))
        .collect();
    if table.len() < 2 {
        return None;
    }
    Some(table.len() - 2)
}

/// A defect summary counts the same defects as its own table, and the two
/// records agree about one movement.
#[test]
fn closure_records_count_the_descriptions_their_defect_tables_list() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut failures: Vec<String> = Vec::new();
    let mut description_counts: Vec<(String, usize)> = Vec::new();
    for record in DESCRIPTION_COUNT_RECORDS {
        let record_path = root.join(record);
        let text = fs::read_to_string(&record_path)
            .unwrap_or_else(|e| panic!("failed to read {record}: {e}"));
        for count in stated_counts_before(&text, "advertised descriptions") {
            description_counts.push((record.to_string(), count));
        }
        let section = text.split("## Defect").nth(1).unwrap_or_default();
        let section = section.split("\n## ").next().unwrap_or(section);
        let Some(summary) = section
            .lines()
            .find(|line| line.contains("advertised descriptions"))
        else {
            continue;
        };
        let Some(descriptions) = stated_counts_before(summary, "advertised descriptions")
            .first()
            .copied()
        else {
            continue;
        };
        let prose = stated_counts_before(summary, "prose statements")
            .first()
            .copied()
            .unwrap_or(0);
        let Some(rows) = defect_table_rows(&text) else {
            failures.push(format!("{record} has a defect summary but no defect table"));
            continue;
        };
        if descriptions + prose != rows {
            failures.push(format!(
                "{record} counts {descriptions} advertised descriptions and {prose} prose statements, but its defect table lists {rows} rows"
            ));
        }
    }
    if let Some((first_record, first)) = description_counts.first() {
        let _ = first_record;
        for (record, count) in &description_counts {
            if count != first {
                failures.push(format!(
                    "{record} states {count} advertised descriptions where the movement changed {first}"
                ));
            }
        }
    } else {
        failures.push("no record in the set states an advertised-description count".to_string());
    }
    assert!(
        failures.is_empty(),
        "a closure record must count the defects its own table lists:\n{}",
        failures.join("\n")
    );
}

/// The production modules that enumerate the tool inventory.
///
/// Construction builds the advertised copy once per process, and
/// `routed_tool_names` is the getter a test uses. A request path that
/// enumerates the inventory clones every registered definition.
const TOOL_INVENTORY_ENUMERATIONS: &[(&str, &str)] = &[
    ("src/mcp/server.rs", "new"),
    ("src/mcp/server.rs", "routed_tool_names"),
];

/// The files a `#[cfg(test)] mod` declaration compiles only for tests.
fn test_module_files(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut paths: Vec<std::path::PathBuf> = Vec::new();
    for source in production_rust_files() {
        let text = fs::read_to_string(&source)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", source.display()));
        let cleaned = strip_comments_and_strings(&text);
        for (position, _) in cleaned.match_indices("cfg(test)") {
            let rest = &cleaned[position + "cfg(test)".len()..];
            let rest = rest.trim_start_matches(|character: char| character != ']');
            let rest = rest.trim_start_matches(']').trim_start();
            let Some(module) = rest.strip_prefix("mod ") else {
                continue;
            };
            let name: String = module
                .chars()
                .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
                .collect();
            if name.is_empty() {
                continue;
            }
            let directory = if source.file_name().is_some_and(|file| file == "mod.rs") {
                source.parent().unwrap_or(root).to_path_buf()
            } else {
                source.with_extension("")
            };
            for candidate in [
                directory.join(format!("{name}.rs")),
                directory.join(&name).join("mod.rs"),
            ] {
                if candidate.is_file() {
                    paths.push(candidate);
                }
            }
        }
    }
    paths.sort();
    paths.dedup();
    paths
}

/// The function a source line declares, if it declares one.
fn declared_function(line: &str) -> Option<String> {
    let index = line.find("fn ")?;
    let name: String = line[index + 3..]
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// The tool inventory is enumerated at construction and by the test-facing
/// getter, and nowhere else.
#[test]
fn the_production_tool_inventory_is_enumerated_only_at_construction() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let test_modules = test_module_files(root);
    let mut sites: Vec<(String, String)> = Vec::new();
    for path in production_rust_files() {
        if test_modules.contains(&path) {
            continue;
        }
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        let cleaned = production_code_clean(&source);
        let mut enclosing = String::new();
        for line in cleaned.lines() {
            if let Some(name) = declared_function(line) {
                enclosing = name;
            }
            if line.contains("list_all(") {
                let relative = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .display()
                    .to_string();
                sites.push((relative, enclosing.clone()));
            }
        }
    }
    let expected: Vec<(String, String)> = TOOL_INVENTORY_ENUMERATIONS
        .iter()
        .map(|(path, function)| (path.to_string(), function.to_string()))
        .collect();
    assert_eq!(
        sites,
        expected,
        "the tool inventory must be enumerated at construction and by routed_tool_names, and nowhere else"
    );
}

#[test]
fn integration_contract_feature_gate_and_preview_probe_docs_match() {
    let contract = read_source("tests/integrations_contract.rs");
    assert_eq!(
        contract.lines().next().map(str::trim),
        Some("#![cfg(feature = \"mock\")]"),
        "tests/integrations_contract.rs must declare its mock feature gate on the first line"
    );
    let gate_sites = [
        (
            "architecture/test-inventory.md",
            "| `integrations_contract` |",
        ),
        (
            "skills/eggsearch-dev/SKILL.md",
            "| `tests/integrations_contract.rs` |",
        ),
        ("architecture/testing.md", "| `integrations_contract` |"),
        (
            "architecture/testing.md",
            "| `tests/integrations_contract.rs` |",
        ),
    ];
    for (path, prefix) in gate_sites {
        let text = read_source(path);
        let line = text
            .lines()
            .find(|line| line.starts_with(prefix))
            .unwrap_or_else(|| panic!("{path} is missing row {prefix}"));
        let gate = line.split('|').nth(2).unwrap_or_default();
        assert!(
            gate.contains("mock"),
            "{path} row must mark the mock feature: {line}"
        );
        assert!(!gate.contains("None"), "{path} must not say None: {line}");
        assert!(
            !gate.to_ascii_lowercase().contains("no feature gate"),
            "{path} must not deny the feature gate: {line}"
        );
    }
    let arch = read_source("architecture/integrations.md");
    assert!(
        arch.lines()
            .any(|line| line.contains("tests/integrations_contract.rs")
                && line.contains("`mock`-gated")),
        "architecture/integrations.md must describe tests/integrations_contract.rs as mock-gated"
    );
    assert!(
        !arch
            .lines()
            .any(|line| line.contains("integrations_contract")
                && (line.contains("no feature gate") || line.contains("`None`"))),
        "architecture/integrations.md must not deny the mock feature gate"
    );
    let docs = read_source("docs/integrations.md");
    for forbidden in [
        "no file is created, no harness binary is invoked",
        "no harness binary is invoked",
    ] {
        assert!(
            !docs.contains(forbidden),
            "docs/integrations.md still claims preview invokes no harness binary"
        );
    }
    assert!(
        docs.contains("bounded `--help` probes"),
        "docs/integrations.md must document the bounded preview capability probes"
    );
    let plan = read_source("src/integrations/plan.rs");
    for probe in ["detect_openclaw_capability", "hermes_supports_yes"] {
        assert!(
            plan.contains(probe),
            "src/integrations/plan.rs must retain bounded preview probe {probe}"
        );
    }
}

fn normalized_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn paragraph_containing(text: &str, needle: &str) -> String {
    let needle = normalized_whitespace(needle);
    text.split("\n\n")
        .map(normalized_whitespace)
        .find(|paragraph| paragraph.contains(&needle))
        .unwrap_or_else(|| panic!("missing paragraph containing {needle:?}"))
}

fn sentence_containing<'a>(paragraph: &'a str, needle: &str) -> &'a str {
    paragraph
        .split(". ")
        .find(|sentence| sentence.contains(needle))
        .unwrap_or_else(|| panic!("missing sentence containing {needle:?}"))
}

fn fenced_code_blocks(markdown: &str, language: &str) -> Vec<String> {
    let opening = format!("```{language}");
    let mut blocks = Vec::new();
    let mut lines = markdown.lines();
    while let Some(line) = lines.next() {
        if line.trim() != opening {
            continue;
        }
        let mut block = String::new();
        for line in lines.by_ref() {
            if line.trim() == "```" {
                break;
            }
            block.push_str(line);
            block.push('\n');
        }
        blocks.push(block);
    }
    blocks
}

fn markdown_table_row<'a>(text: &'a str, first_cell: &str, width: usize) -> Vec<&'a str> {
    text.lines()
        .find_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            if cells.len() == width && cells[1] == first_cell {
                Some(cells)
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("markdown table is missing row {first_cell:?}"))
}

fn adapter_ids_and_apply_modes(registry: &str) -> Vec<(String, String)> {
    let start = registry
        .find("pub static ADAPTERS")
        .expect("src/integrations/registry.rs must define ADAPTERS");
    let body = &registry[start..];
    let end = body.find("];").expect("ADAPTERS must close");
    body[..end]
        .split("Adapter {")
        .skip(1)
        .map(|block| {
            let id = quoted_field(block, "id").expect("adapter must declare an id");
            let apply_mode =
                quoted_field(block, "apply_mode").expect("adapter must declare an apply_mode");
            (id, apply_mode)
        })
        .collect()
}

fn quoted_field(block: &str, field: &str) -> Option<String> {
    let marker = format!("{field}: \"");
    let start = block.find(&marker)? + marker.len();
    let rest = &block[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn adapter_binaries(registry: &str, id: &str) -> Vec<String> {
    let marker = format!("id: \"{id}\",");
    let start = registry
        .find(&marker)
        .unwrap_or_else(|| panic!("registry is missing adapter {id}"));
    let line = registry[start..]
        .lines()
        .find(|line| line.trim_start().starts_with("binaries:"))
        .unwrap_or_else(|| panic!("adapter {id} is missing its binaries declaration"));
    let open = line
        .find('[')
        .unwrap_or_else(|| panic!("adapter {id} binaries declaration has no list: {line}"));
    let close = line.rfind(']').unwrap_or_else(|| {
        panic!("adapter {id} binaries declaration has no closing bracket: {line}")
    });
    let mut rest = &line[open + 1..close];
    let mut binaries = Vec::new();
    while let Some(quote) = rest.find('"') {
        let after = &rest[quote + 1..];
        let end = after.find('"').unwrap_or_else(|| {
            panic!("adapter {id} binaries declaration has an unterminated string")
        });
        binaries.push(after[..end].to_string());
        rest = &after[end + 1..];
    }
    binaries
}

#[test]
fn integration_user_docs_truth_and_discoverability_match() {
    let docs = read_source("docs/integrations.md");
    let docs_flat = normalized_whitespace(&docs);
    for forbidden in [
        "Additive fields",
        "seven original ids stay unchanged",
        "entries now include",
        "PR #31979",
        "issue #31970",
        "researched on 2026-12-18",
    ] {
        assert!(
            !docs_flat.contains(forbidden),
            "docs/integrations.md still contains removed history phrase {forbidden:?}"
        );
    }
    let roadmap = normalized_whitespace(&read_source(
        "plans/subsystems/harness-integration-roadmap.md",
    ));
    for provenance in ["PR #31979", "issue #31970", "2026-12-18"] {
        assert!(
            roadmap.contains(provenance),
            "harness integration roadmap must retain Hermes provenance {provenance:?}"
        );
    }

    let command_source = read_source("src/commands/integrate.rs");
    let header_literal = command_source
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("\"client\\tavailable\\t"))
        .expect("src/commands/integrate.rs must contain the integrate list header literal");
    let header = header_literal
        .trim_end_matches(',')
        .trim_matches('"')
        .replace("\\t", "\t");
    let expected_columns: Vec<&str> = header.split('\t').collect();
    let tabular_sample = fenced_code_blocks(&docs, "text")
        .into_iter()
        .find(|block| block.lines().next() == Some(header.as_str()))
        .expect("docs/integrations.md must include an integrate list text sample with the source header");
    let tabular_lines: Vec<&str> = tabular_sample.lines().collect();
    assert!(
        tabular_lines.len() >= 2,
        "docs/integrations.md integrate list sample must include a data row"
    );
    assert_eq!(
        tabular_lines[0].split('\t').collect::<Vec<_>>(),
        expected_columns,
        "docs/integrations.md integrate list sample columns must match the source header"
    );
    let sample_row: Vec<&str> = tabular_lines[1].split('\t').collect();
    assert_eq!(
        sample_row.len(),
        expected_columns.len(),
        "docs/integrations.md integrate list sample row must have one cell per column"
    );
    assert_eq!(
        sample_row[0], "codegg",
        "docs/integrations.md integrate list sample must show a codegg row"
    );

    let plan_source = read_source("src/integrations/plan.rs");
    let summary_start = plan_source
        .find("pub struct IntegrationSummary {")
        .expect("src/integrations/plan.rs must define IntegrationSummary");
    let summary_open = summary_start
        + plan_source[summary_start..]
            .find('{')
            .expect("IntegrationSummary must have a body");
    let summary_close = summary_start
        + plan_source[summary_start..]
            .find('}')
            .expect("IntegrationSummary must close");
    let summary_fields: Vec<&str> = plan_source[summary_open + 1..summary_close]
        .lines()
        .filter_map(|line| line.trim().strip_prefix("pub "))
        .filter_map(|field| field.split(':').next())
        .map(str::trim)
        .filter(|field| !field.is_empty())
        .collect();
    assert_eq!(
        summary_fields.len(),
        9,
        "IntegrationSummary must keep the nine documented report fields"
    );
    let json_sample = fenced_code_blocks(&docs, "json")
        .into_iter()
        .filter_map(|block| serde_json::from_str::<serde_json::Value>(&block).ok())
        .find(|value| {
            value.as_array().is_some_and(|items| {
                items.iter().any(|item| {
                    item.get("client").and_then(|value| value.as_str()) == Some("codegg")
                })
            })
        })
        .expect("docs/integrations.md must include an integrate list --json sample with a codegg object");
    let object = json_sample
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item.get("client").and_then(|value| value.as_str()) == Some("codegg"))
        .unwrap()
        .as_object()
        .unwrap();
    let documented_fields: BTreeSet<&str> = object.keys().map(String::as_str).collect();
    let expected_fields: BTreeSet<&str> = summary_fields.iter().copied().collect();
    assert_eq!(
        documented_fields, expected_fields,
        "docs/integrations.md JSON sample must use the IntegrationSummary fields"
    );

    let readme = read_source("README.md");
    let registry = read_source("src/integrations/registry.rs");
    let adapters = adapter_ids_and_apply_modes(&registry);
    assert_eq!(
        adapters.len(),
        27,
        "src/integrations/registry.rs must declare 27 adapters"
    );
    let readme_bash = fenced_code_blocks(&readme, "bash");
    let setup_lines: Vec<&str> = readme_bash
        .iter()
        .flat_map(|block| block.lines())
        .filter(|line| line.starts_with("eggsearch integrate "))
        .collect();
    for (id, apply_mode) in &adapters {
        let prefix = format!("eggsearch integrate {id}");
        let mut matching: Vec<&str> = Vec::new();
        for line in &setup_lines {
            if *line == prefix.as_str() || line.starts_with(&format!("{prefix} ")) {
                matching.push(*line);
            }
        }
        assert!(
            !matching.is_empty(),
            "README.md Quickstart must include a setup command for adapter {id}"
        );
        if apply_mode == "print-only" {
            assert!(
                matching.contains(&prefix.as_str()),
                "README.md print-only adapter {id} must show the preview command"
            );
            assert!(
                matching.iter().all(|line| !line.contains("--apply")),
                "README.md print-only adapter {id} must not show --apply"
            );
        } else if id == "roo-code" {
            assert!(
                matching
                    .iter()
                    .any(|line| line.contains("--scope project --apply")),
                "README.md roo-code must show its project apply command"
            );
        } else {
            assert!(
                matching.iter().any(|line| line.contains("--apply")),
                "README.md adapter {id} must show a command with --apply"
            );
        }
    }
    for forbidden in [
        "| Harness (id / aliases) | Scopes | Apply | Readback |",
        "| Charm Crush (`crush`) | user | print-only | unavailable |",
    ] {
        assert!(
            !readme.contains(forbidden),
            "README.md must not retain the removed harness matrix row {forbidden:?}"
        );
    }
    for required in [
        "eggsearch integrate list",
        "--scope project",
        "--transport http",
        "eggsearch mcp serve --bind 127.0.0.1:11320 --path /mcp",
        "docs/integrations.md",
        "`eggsearch integrate roo-code`",
    ] {
        assert!(
            readme.contains(required),
            "README.md Quickstart must contain {required:?}"
        );
    }

    let python_readme = read_source("bindings/python/PYTHON_README.md");
    assert!(
        python_readme.contains(
            &readme[readme
                .find("## Quickstart")
                .expect("README.md must keep the Quickstart heading")
                ..readme
                    .find("## MCP tools")
                    .expect("README.md must keep the MCP tools heading")]
        ),
        "bindings/python/PYTHON_README.md Quickstart must mirror README.md"
    );

    let kilo = markdown_table_row(&docs, "Kilo Code (`kilo`)", 7);
    assert_eq!(kilo[2], "user, project (project print-only)");
    assert!(kilo[4].contains("else unavailable"));
    let copilot = markdown_table_row(&docs, "GitHub Copilot CLI (`copilot`)", 7);
    assert_eq!(copilot[2], "user, project (project print-only)");
    assert_eq!(copilot[4], "strict JSON for user");
    let roo = markdown_table_row(&docs, "Roo Code (`roo-code`, alias `roo`)", 7);
    assert_eq!(roo[2], "user (print-only), project");
    assert_eq!(roo[3], "project strict JSON; user print-only");
    assert_eq!(roo[4], "strict JSON for project");
    assert!(
        docs_flat.contains(
            "Readback uses `hermes mcp list --json` when available, otherwise `unavailable`"
        ),
        "docs/integrations.md Hermes readback must name the bounded JSON command and fallback"
    );

    let docs_availability = paragraph_containing(
        &docs,
        "reports whether a declared harness binary is on `PATH`",
    );
    assert!(
        docs_availability.contains("does not report whether preview or apply can work"),
        "docs/integrations.md availability must describe what available does not report"
    );
    assert!(
        docs_availability.contains("Strict JSON apply does not require a binary"),
        "docs/integrations.md availability must state strict JSON apply needs no binary"
    );
    let registry = read_source("src/integrations/registry.rs");
    for (id, display) in [
        ("minimax-code", "MiniMax Code (`minimax-code`"),
        ("roo-code", "Roo Code (`roo-code`"),
        ("cline-vscode", "Cline VS Code extension (`cline-vscode`"),
    ] {
        let binaries = adapter_binaries(&registry, id);
        let sentence = sentence_containing(&docs_availability, display);
        let expected_binaries = format!("`binaries: {:?}`", binaries);
        assert!(
            sentence.contains(&expected_binaries),
            "docs/integrations.md availability for {id} must match registry {expected_binaries}: {sentence}"
        );
        if binaries.is_empty() {
            assert!(
                sentence.contains("`available: false`"),
                "docs/integrations.md availability for {id} must state available: false"
            );
        }
    }
    let minimax_availability =
        sentence_containing(&docs_availability, "MiniMax Code (`minimax-code`");
    assert!(minimax_availability.contains("`mcode`"));
    assert!(minimax_availability.contains("strict JSON apply still works"));

    let http_section = docs
        .split("### HTTP transport")
        .nth(1)
        .and_then(|rest| rest.split("\n### ").next())
        .expect("docs/integrations.md must contain an HTTP transport section");
    let http_section = normalized_whitespace(http_section);
    let serve_command = "eggsearch mcp serve --bind 127.0.0.1:11320 --path /mcp";
    for required in [
        serve_command,
        "eggsearch integrate <harness> --transport http --apply",
        "`mcp serve` starts the server and does not register clients",
        "loopback addresses only",
        "](service.md)",
    ] {
        assert!(
            http_section.contains(required),
            "docs/integrations.md HTTP transport section must contain {required:?}"
        );
    }
    let service = read_source("docs/service.md");
    assert!(
        service.contains("integrations.md#http-transport"),
        "docs/service.md must link integrations.md#http-transport"
    );
    let installation = read_source("docs/installation.md");
    assert!(
        installation.contains("integrations.md#http-transport"),
        "docs/installation.md must link integrations.md#http-transport"
    );
    assert!(
        installation.contains(serve_command),
        "docs/installation.md must show the HTTP server prerequisite command"
    );
    assert!(
        installation.contains("eggsearch integrate <harness> --transport http --apply"),
        "docs/installation.md must show the HTTP registration command"
    );

    let deployment = read_source("docs/deployment.md");
    let deployment_flat = normalized_whitespace(&deployment);
    let installation_flat = normalized_whitespace(&installation);
    let readme_flat = normalized_whitespace(&readme);
    let canonical_failure = "An integration failure exits nonzero, leaves the verified binary installed, and prints the rerunnable absolute-path command.";
    assert!(
        docs_flat.contains(canonical_failure),
        "docs/integrations.md must retain the canonical installer failure sentence"
    );
    assert!(
        docs.contains("## One-command installer integration"),
        "docs/integrations.md must retain the canonical installer section"
    );
    for (path, text) in [
        ("README.md", readme_flat.as_str()),
        ("docs/installation.md", installation_flat.as_str()),
        ("docs/deployment.md", deployment_flat.as_str()),
    ] {
        assert!(
            text.contains("integrations.md#one-command-installer-integration"),
            "{path} must link the canonical installer integration section"
        );
        assert!(
            !text.contains(canonical_failure),
            "{path} must not repeat the canonical installer failure sentence"
        );
    }
}
