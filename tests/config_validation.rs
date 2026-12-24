use eggsearch::core::config::{ApiProviderConfig, AppConfig, FetchProxyMode, McpToolPreset, Mode};
use eggsearch::core::knowledge_delta::{resolve_cutoff, CutoffOrigin, CutoffPolicy, DatePrecision};
use eggsearch::core::provider::KNOWN_PROVIDER_IDS;

fn default_config() -> AppConfig {
    AppConfig::default()
}

#[test]
fn challenge_defaults_match_the_shipped_bounded_values() {
    let challenge = default_config().search.challenge;
    assert!(challenge.enabled);
    assert_eq!(challenge.max_difficulty, 6);
    assert_eq!(challenge.max_attempts, 100_000_000);
    assert_eq!(challenge.timeout_ms, 20_000);
    assert_eq!(challenge.cookie_ttl_seconds, 240);
}

#[test]
fn documents_enabled_defaults_to_the_compiled_feature() {
    let config = AppConfig::default();
    assert_eq!(config.fetch.documents_enabled, cfg!(feature = "documents"));
}

#[test]
fn documents_enabled_parses_from_toml() {
    let config: AppConfig = toml::from_str("[fetch]\ndocuments_enabled = false\n").unwrap();
    assert!(!config.fetch.documents_enabled);
}

#[test]
fn unknown_toml_top_level_key_is_silently_ignored() {
    let toml = r#"
[unknown_section]
foo = "bar"

[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 8000
default_providers = ["duckduckgo"]
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert_eq!(cfg.search.mode, Mode::Live);
}

#[test]
fn mcp_schema_profile_defaults_to_full_and_accepts_compact() {
    use eggsearch::core::config::McpSchemaProfile;

    assert_eq!(
        AppConfig::default().mcp.schema_profile,
        McpSchemaProfile::Full
    );
    let config: AppConfig = toml::from_str("[mcp]\nschema_profile = 'compact'\n").unwrap();
    assert_eq!(config.mcp.schema_profile, McpSchemaProfile::Compact);
    assert_eq!(config.mcp.brief_max_chars, 8_000);
}

#[test]
fn mcp_tool_preset_defaults_to_full_and_round_trips_every_value() {
    assert_eq!(AppConfig::default().mcp.tool_preset, McpToolPreset::Full);
    assert_eq!(McpToolPreset::default(), McpToolPreset::Full);
    for (raw, expected) in [
        ("full", McpToolPreset::Full),
        ("research", McpToolPreset::Research),
        ("code", McpToolPreset::Code),
        ("minimal", McpToolPreset::Minimal),
    ] {
        let config: AppConfig = toml::from_str(&format!("[mcp]\ntool_preset = '{raw}'\n")).unwrap();
        assert_eq!(config.mcp.tool_preset, expected, "tool_preset {raw}");
        assert_eq!(config.mcp.tool_preset.as_str(), raw);
        assert_eq!(
            config.mcp.schema_profile,
            eggsearch::core::config::McpSchemaProfile::Full,
            "tool_preset must not change the schema profile default"
        );
        assert_eq!(
            config.mcp.brief_max_chars, 8_000,
            "tool_preset must not change response_detail budgets"
        );
    }
}

#[test]
fn unknown_mcp_tool_preset_is_a_parse_error_naming_valid_values() {
    let err = toml::from_str::<AppConfig>("[mcp]\ntool_preset = 'moderate'\n").unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains("unknown variant") && message.contains("moderate"),
        "parse error must identify the rejected value: {message}"
    );
    for value in ["full", "research", "code", "minimal"] {
        assert!(
            message.contains(value),
            "parse error must list `{value}`: {message}"
        );
    }
}

#[test]
fn brief_character_budget_is_bounded() {
    let mut config = AppConfig::default();
    config.mcp.brief_max_chars = 511;
    assert!(config
        .validate()
        .unwrap_err()
        .to_string()
        .contains("brief_max_chars"));
    config.mcp.brief_max_chars = 8_000;
    assert!(config.validate().is_ok());
    config.mcp.brief_max_chars = 32_001;
    assert!(config
        .validate()
        .unwrap_err()
        .to_string()
        .contains("brief_max_chars"));
}

#[test]
fn excerpt_budget_defaults_and_toml_bounds() {
    assert_eq!(
        AppConfig::default().mcp.excerpt_budget_chars,
        eggsearch::core::config::DEFAULT_EXCERPT_BUDGET_CHARS
    );
    let config: AppConfig = toml::from_str("[mcp]\nexcerpt_budget_chars = 2500\n").unwrap();
    assert_eq!(config.mcp.excerpt_budget_chars, 2_500);
    assert!(config.validate().is_ok());

    let inherited: AppConfig = toml::from_str("[mcp]\nschema_profile = 'compact'\n").unwrap();
    assert_eq!(inherited.mcp.excerpt_budget_chars, 4_000);

    let independent: AppConfig =
        toml::from_str("[mcp]\nbrief_max_chars = 512\nexcerpt_budget_chars = 4000\n").unwrap();
    assert!(independent.validate().is_ok());

    for value in [255usize, 32_001] {
        let text = format!("[mcp]\nexcerpt_budget_chars = {value}\n");
        let config: AppConfig = toml::from_str(&text).unwrap();
        let err = config
            .validate()
            .expect_err("out-of-range excerpt budget must fail");
        assert!(
            err.to_string().contains("excerpt_budget_chars"),
            "got: {err}"
        );
    }

    for value in [256usize, 32_000] {
        let text = format!("[mcp]\nexcerpt_budget_chars = {value}\n");
        let config: AppConfig = toml::from_str(&text).unwrap();
        assert!(config.validate().is_ok(), "{value}");
    }
}

#[test]
fn unknown_toml_search_key_is_silently_ignored() {
    let toml = r#"
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 8000
default_providers = ["duckduckgo"]
bogus_field = 42
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert_eq!(cfg.search.timeout_ms, 8000);
}

#[test]
fn invalid_duration_string_in_timeout_ms_rejected() {
    let toml = r#"
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = "30s"
default_providers = ["duckduckgo"]
"#;
    let err = toml::from_str::<AppConfig>(toml).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("timeout_ms") || msg.contains("invalid type") || msg.contains("string"),
        "expected type mismatch for timeout_ms, got: {msg}"
    );
}

#[test]
fn invalid_duration_string_in_fetch_timeout_ms_rejected() {
    let toml = r#"
[fetch]
timeout_ms = "5m"
"#;
    let err = toml::from_str::<AppConfig>(toml).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("timeout_ms") || msg.contains("invalid type") || msg.contains("string"),
        "expected type mismatch for fetch timeout_ms, got: {msg}"
    );
}

#[test]
fn negative_number_in_unsigned_field_rejected() {
    let toml = r#"
[search]
mode = "live"
default_max_results = -5
max_results_cap = 50
max_query_chars = 512
timeout_ms = 8000
default_providers = ["duckduckgo"]
"#;
    let err = toml::from_str::<AppConfig>(toml).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("default_max_results")
            || msg.contains("invalid type")
            || msg.contains("number"),
        "expected error for negative default_max_results, got: {msg}"
    );
}

#[test]
fn negative_timeout_ms_rejected() {
    let toml = r#"
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = -1000
default_providers = ["duckduckgo"]
"#;
    let err = toml::from_str::<AppConfig>(toml).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("timeout_ms") || msg.contains("invalid type") || msg.contains("number"),
        "expected error for negative timeout_ms, got: {msg}"
    );
}

#[test]
fn negative_fetch_max_bytes_rejected() {
    let toml = r#"
[fetch]
max_bytes = -1
"#;
    let err = toml::from_str::<AppConfig>(toml).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("max_bytes") || msg.contains("invalid type") || msg.contains("number"),
        "expected error for negative max_bytes, got: {msg}"
    );
}

#[test]
fn negative_fetch_timeout_ms_rejected() {
    let toml = r#"
[fetch]
timeout_ms = -42
"#;
    let err = toml::from_str::<AppConfig>(toml).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("timeout_ms") || msg.contains("invalid type") || msg.contains("number"),
        "expected error for negative fetch timeout_ms, got: {msg}"
    );
}

#[test]
fn unknown_provider_id_in_default_providers_rejected_by_validate() {
    let mut cfg = default_config();
    cfg.search
        .default_providers
        .push("nonexistent_provider".to_string());
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string()
            .contains("unknown provider: nonexistent_provider"),
        "got: {err}"
    );
}

#[test]
fn unknown_provider_id_in_providers_map_rejected_by_validate() {
    let mut cfg = default_config();
    cfg.search
        .providers
        .insert("nonexistent_provider".to_string(), true);
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string()
            .contains("unknown provider: nonexistent_provider"),
        "got: {err}"
    );
}

#[test]
fn unknown_provider_id_in_default_providers_serde_accepts() {
    let toml = r#"
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 8000
default_providers = ["duckduckgo", "ghost_provider"]

[search.providers]
duckduckgo = true
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert!(cfg
        .search
        .default_providers
        .contains(&"ghost_provider".to_string()));
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("ghost_provider"));
}

#[test]
fn unknown_provider_id_in_providers_map_serde_accepts() {
    let toml = r#"
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 8000
default_providers = ["duckduckgo"]

[search.providers]
duckduckgo = true
ghost_provider = true
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert!(cfg.search.providers.contains_key("ghost_provider"));
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("ghost_provider"));
}

#[test]
fn resolve_providers_rejects_unknown_in_explicit_override() {
    let cfg = default_config();
    let err = cfg
        .resolve_providers(&["nonexistent_provider".to_string()])
        .unwrap_err();
    assert!(err.to_string().contains("unknown provider"), "got: {err}");
}

#[test]
fn resolve_providers_rejects_disabled_provider_in_explicit_override() {
    let mut cfg = default_config();
    cfg.search.providers.insert("mojeek".to_string(), false);
    let err = cfg.resolve_providers(&["mojeek".to_string()]).unwrap_err();
    assert!(err.to_string().contains("disabled"), "got: {err}");
}

#[test]
fn validate_rejects_zero_fetch_timeout_ms() {
    let mut cfg = default_config();
    cfg.fetch.timeout_ms = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("timeout_ms"));
}

#[test]
fn validate_rejects_zero_search_timeout_ms() {
    let mut cfg = default_config();
    cfg.search.timeout_ms = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("timeout_ms"));
}

#[test]
fn validate_rejects_zero_max_bytes() {
    let mut cfg = default_config();
    cfg.fetch.max_bytes = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("max_bytes"));
}

#[test]
fn validate_rejects_max_chars_cap_below_default() {
    let mut cfg = default_config();
    cfg.fetch.max_chars_cap = 100;
    cfg.fetch.max_chars_default = 12_000;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("max_chars_cap"));
}

#[test]
fn validate_rejects_max_results_cap_below_default() {
    let mut cfg = default_config();
    cfg.search.default_max_results = 50;
    cfg.search.max_results_cap = 10;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("default_max_results"));
}

#[test]
fn validate_rejects_zero_default_max_results() {
    let mut cfg = default_config();
    cfg.search.default_max_results = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("default_max_results"));
}

#[test]
fn validate_rejects_zero_max_results_cap() {
    let mut cfg = default_config();
    cfg.search.max_results_cap = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("max_results_cap"));
}

#[test]
fn validate_rejects_zero_max_query_chars() {
    let mut cfg = default_config();
    cfg.search.max_query_chars = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("max_query_chars"));
}

#[test]
fn validate_accepts_defaults() {
    let cfg = default_config();
    assert!(cfg.validate().is_ok());
}

#[test]
fn validate_rejects_live_mode_with_no_providers_and_no_api() {
    let mut cfg = default_config();
    cfg.search.mode = Mode::Live;
    for key in cfg.search.providers.keys().cloned().collect::<Vec<_>>() {
        cfg.search.providers.insert(key, false);
    }
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string().contains("no traditional providers")
            || err.to_string().contains("no API providers"),
        "got: {err}"
    );
}

#[test]
fn validate_allows_off_mode_with_no_providers() {
    let mut cfg = default_config();
    cfg.search.mode = Mode::Off;
    for key in cfg.search.providers.keys().cloned().collect::<Vec<_>>() {
        cfg.search.providers.insert(key, false);
    }
    assert!(cfg.validate().is_ok());
}

#[test]
fn shipped_search_timeout_default_is_15000_ms() {
    let config = AppConfig::default();
    assert_eq!(config.search.timeout_ms, 15_000);
}

#[test]
fn default_config_has_expected_values() {
    let cfg = default_config();
    assert_eq!(cfg.search.mode, Mode::Live);
    assert_eq!(cfg.mcp.tool_preset, McpToolPreset::Full);
    assert_eq!(cfg.search.default_max_results, 10);
    assert_eq!(cfg.search.max_results_cap, 50);
    assert_eq!(cfg.search.max_query_chars, 512);
    assert_eq!(cfg.search.timeout_ms, 15_000);
    assert!(cfg.search.sanitize_output);
    assert!(cfg.fetch.enabled);
    assert_eq!(cfg.fetch.timeout_ms, 8000);
    assert_eq!(cfg.fetch.max_bytes, 2_000_000);
    assert_eq!(cfg.fetch.max_chars_default, 12_000);
    assert_eq!(cfg.fetch.max_chars_cap, 50_000);
    assert_eq!(cfg.fetch.redirect_limit, 5);
    assert!(!cfg.fetch.allow_private_network);
    assert!(!cfg.fetch.allow_localhost);
    assert!(cfg.fetch.sanitize_output);
    assert_eq!(cfg.fetch.pdf_enabled, cfg!(feature = "pdf"));
    assert_eq!(cfg.fetch.browser.enabled, cfg!(feature = "browser"));
    assert_eq!(cfg.fetch.browser.policy, "auto");
    assert_eq!(cfg.fetch.browser.resource_policy, "full");
    assert!(cfg.fetch.browser.js_heap_mb.is_none());
    assert_eq!(
        cfg.fetch.browser.idle_timeout_ms,
        eggsearch::core::config::DEFAULT_BROWSER_IDLE_TIMEOUT_MS
    );
    assert_eq!(cfg.fetch.pdf_max_bytes, 16_777_216);
    assert_eq!(cfg.fetch.pdf_max_decompressed_bytes, 67_108_864);
    assert!(!cfg.local.enabled);
    assert!(cfg.local.roots.is_empty());
    assert_eq!(cfg.local.pdf_max_file_bytes, 16_777_216);
}

#[test]
fn default_search_section_has_all_expected_providers() {
    let cfg = default_config();
    assert_eq!(cfg.search.providers.get("duckduckgo"), Some(&true));
    assert_eq!(cfg.search.providers.get("brave"), Some(&true));
    assert_eq!(cfg.search.providers.get("startpage"), Some(&true));
    assert_eq!(cfg.search.providers.get("yahoo"), Some(&true));
    assert_eq!(cfg.search.providers.get("mojeek"), Some(&false));
    assert_eq!(cfg.search.providers.get("searxng"), Some(&false));
}

#[test]
fn default_providers_match_docs() {
    let cfg = default_config();
    assert_eq!(
        cfg.search.default_providers,
        vec!["duckduckgo", "brave", "yahoo"]
    );
}

#[test]
fn round_trip_preserves_all_fields() {
    let cfg = default_config();
    let text = toml::to_string(&cfg).unwrap();
    let parsed: AppConfig = toml::from_str(&text).unwrap();
    assert_eq!(parsed.search.mode, cfg.search.mode);
    assert_eq!(
        parsed.search.default_max_results,
        cfg.search.default_max_results
    );
    assert_eq!(parsed.search.max_results_cap, cfg.search.max_results_cap);
    assert_eq!(parsed.search.max_query_chars, cfg.search.max_query_chars);
    assert_eq!(parsed.search.timeout_ms, cfg.search.timeout_ms);
    assert_eq!(
        parsed.search.default_providers,
        cfg.search.default_providers
    );
    assert_eq!(parsed.search.providers, cfg.search.providers);
    assert_eq!(parsed.search.sanitize_output, cfg.search.sanitize_output);
    assert_eq!(parsed.fetch.enabled, cfg.fetch.enabled);
    assert_eq!(parsed.fetch.timeout_ms, cfg.fetch.timeout_ms);
    assert_eq!(parsed.fetch.max_bytes, cfg.fetch.max_bytes);
    assert_eq!(parsed.fetch.max_chars_default, cfg.fetch.max_chars_default);
    assert_eq!(parsed.fetch.max_chars_cap, cfg.fetch.max_chars_cap);
    assert_eq!(parsed.fetch.redirect_limit, cfg.fetch.redirect_limit);
    assert_eq!(
        parsed.fetch.allow_private_network,
        cfg.fetch.allow_private_network
    );
    assert_eq!(parsed.fetch.allow_localhost, cfg.fetch.allow_localhost);
    assert_eq!(parsed.fetch.sanitize_output, cfg.fetch.sanitize_output);
    assert_eq!(parsed.fetch.pdf_enabled, cfg.fetch.pdf_enabled);
    assert_eq!(parsed.fetch.pdf_max_bytes, cfg.fetch.pdf_max_bytes);
    assert_eq!(parsed.local.enabled, cfg.local.enabled);
    assert_eq!(
        parsed.local.pdf_max_file_bytes,
        cfg.local.pdf_max_file_bytes
    );
}

#[test]
fn toml_parse_minimal_config() {
    let toml = r#"
[search]
mode = "live"
default_max_results = 5
max_results_cap = 20
max_query_chars = 256
timeout_ms = 4000
default_providers = ["duckduckgo"]

[search.providers]
duckduckgo = true
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert_eq!(cfg.search.default_max_results, 5);
    assert_eq!(cfg.search.max_results_cap, 20);
    assert_eq!(cfg.search.timeout_ms, 4000);
    assert_eq!(cfg.search.default_providers, vec!["duckduckgo"]);
}

#[test]
fn toml_parse_fetch_overrides() {
    let toml = r#"
[fetch]
enabled = false
timeout_ms = 15000
max_bytes = 5000000
max_chars_default = 20000
max_chars_cap = 100000
redirect_limit = 10
allow_private_network = true
allow_localhost = true
sanitize_output = false
pdf_enabled = true
pdf_max_pages = 50
pdf_max_chars_per_page = 24000
pdf_max_total_chars = 100000
pdf_max_bytes = 33554432
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert!(!cfg.fetch.enabled);
    assert_eq!(cfg.fetch.timeout_ms, 15000);
    assert_eq!(cfg.fetch.max_bytes, 5_000_000);
    assert_eq!(cfg.fetch.max_chars_default, 20_000);
    assert_eq!(cfg.fetch.max_chars_cap, 100_000);
    assert_eq!(cfg.fetch.redirect_limit, 10);
    assert!(cfg.fetch.allow_private_network);
    assert!(cfg.fetch.allow_localhost);
    assert!(!cfg.fetch.sanitize_output);
    assert!(cfg.fetch.pdf_enabled);
    assert_eq!(cfg.fetch.pdf_max_pages, 50);
    assert_eq!(cfg.fetch.pdf_max_chars_per_page, 24_000);
    assert_eq!(cfg.fetch.pdf_max_total_chars, 100_000);
    assert_eq!(cfg.fetch.pdf_max_bytes, 33_554_432);
}

#[test]
fn toml_absent_local_pdf_max_file_bytes_uses_default() {
    let cfg: AppConfig = toml::from_str("[local]\nenabled = false\n").unwrap();
    assert_eq!(cfg.local.pdf_max_file_bytes, 16_777_216);
}

#[test]
fn validate_rejects_local_pdf_max_file_bytes_out_of_range() {
    let mut cfg = default_config();
    cfg.local.pdf_max_file_bytes = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("pdf_max_file_bytes"));

    let mut cfg = default_config();
    cfg.local.pdf_max_file_bytes = 268_435_457;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("pdf_max_file_bytes"));

    let mut cfg = default_config();
    cfg.local.pdf_max_file_bytes = 268_435_456;
    assert!(cfg.validate().is_ok());
}

#[test]
fn toml_absent_pdf_max_bytes_uses_default() {
    let toml = r#"
[fetch]
pdf_enabled = true
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert_eq!(cfg.fetch.pdf_max_bytes, 16_777_216);
    assert_eq!(cfg.fetch_limits().pdf_max_bytes, 16_777_216);
}

#[test]
fn validate_rejects_pdf_max_bytes_out_of_range() {
    let mut cfg = default_config();
    cfg.fetch.pdf_max_bytes = 0;
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string().contains("pdf_max_bytes"),
        "expected pdf_max_bytes range error, got: {err}"
    );

    let mut cfg = default_config();
    cfg.fetch.pdf_max_bytes = 268_435_457;
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string().contains("pdf_max_bytes"),
        "expected pdf_max_bytes range error, got: {err}"
    );

    let mut cfg = default_config();
    cfg.fetch.pdf_max_bytes = 268_435_456;
    assert!(cfg.validate().is_ok());
}

#[test]
fn toml_absent_pdf_max_decompressed_bytes_uses_default() {
    let toml = r#"
[fetch]
pdf_enabled = true
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert_eq!(cfg.fetch.pdf_max_decompressed_bytes, 67_108_864);
    assert_eq!(cfg.fetch_limits().pdf_max_decompressed_bytes, 67_108_864);
}

#[test]
fn toml_parse_pdf_max_decompressed_bytes() {
    let toml = r#"
[fetch]
pdf_max_decompressed_bytes = 134217728
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert_eq!(cfg.fetch.pdf_max_decompressed_bytes, 134_217_728);
    assert_eq!(cfg.fetch_limits().pdf_max_decompressed_bytes, 134_217_728);
}

#[test]
fn validate_rejects_pdf_max_decompressed_bytes_out_of_range() {
    let mut cfg = default_config();
    cfg.fetch.pdf_max_decompressed_bytes = 1_048_575;
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string().contains("pdf_max_decompressed_bytes"),
        "expected pdf_max_decompressed_bytes range error, got: {err}"
    );

    let mut cfg = default_config();
    cfg.fetch.pdf_max_decompressed_bytes = 1_073_741_825;
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string().contains("pdf_max_decompressed_bytes"),
        "expected pdf_max_decompressed_bytes range error, got: {err}"
    );

    let mut cfg = default_config();
    cfg.fetch.pdf_max_decompressed_bytes = 1_048_576;
    assert!(cfg.validate().is_ok());
    cfg.fetch.pdf_max_decompressed_bytes = 1_073_741_824;
    assert!(cfg.validate().is_ok());
}

#[test]
fn toml_parse_local_workspace() {
    let toml = r#"
[local]
enabled = true
roots = ["/tmp/workspace"]
max_file_bytes = 2097152
max_indexed_files = 100000
include_hidden = true
respect_gitignore = false
follow_symlinks = true
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert!(cfg.local.enabled);
    assert_eq!(cfg.local.roots.len(), 1);
    assert_eq!(cfg.local.max_file_bytes, 2_097_152);
    assert_eq!(cfg.local.max_indexed_files, 100_000);
    assert!(cfg.local.include_hidden);
    assert!(!cfg.local.respect_gitignore);
    assert!(cfg.local.follow_symlinks);
}

#[test]
fn validate_rejects_local_enabled_without_roots() {
    let mut cfg = default_config();
    cfg.local.enabled = true;
    cfg.local.roots.clear();
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string().contains("[local]") && err.to_string().contains("roots"),
        "got: {err}"
    );
}

#[test]
fn validate_rejects_zero_local_max_file_bytes() {
    let mut cfg = default_config();
    cfg.local.enabled = true;
    cfg.local.roots = vec!["/tmp".into()];
    cfg.local.max_file_bytes = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("max_file_bytes"), "got: {err}");
}

#[test]
fn validate_rejects_zero_local_max_indexed_files() {
    let mut cfg = default_config();
    cfg.local.enabled = true;
    cfg.local.roots = vec!["/tmp".into()];
    cfg.local.max_indexed_files = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("max_indexed_files"), "got: {err}");
}

#[test]
fn validate_rejects_batch_max_items_cap_below_default() {
    let mut cfg = default_config();
    cfg.fetch.batch_max_items = 10;
    cfg.fetch.batch_max_items_cap = 5;
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string().contains("batch_max_items_cap"),
        "got: {err}"
    );
}

#[test]
fn validate_rejects_batch_max_total_chars_cap_below_default() {
    let mut cfg = default_config();
    cfg.fetch.batch_max_total_chars = 50000;
    cfg.fetch.batch_max_total_chars_cap = 10000;
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string().contains("batch_max_total_chars_cap"),
        "got: {err}"
    );
}

#[test]
fn validate_rejects_zero_batch_max_items() {
    let mut cfg = default_config();
    cfg.fetch.batch_max_items = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("batch_max_items"), "got: {err}");
}

#[test]
fn validate_rejects_zero_batch_concurrency() {
    let mut cfg = default_config();
    cfg.fetch.batch_concurrency = 0;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("batch_concurrency"), "got: {err}");
}

#[test]
fn api_provider_rejects_missing_key_env_when_enabled() {
    let mut cfg = default_config();
    cfg.search.api.insert(
        "brave_api".to_string(),
        ApiProviderConfig {
            enabled: true,
            api_key_env: None,
            base_url: None,
        },
    );
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("api_key_env"), "got: {err}");
}

#[test]
fn api_provider_rejects_empty_key_env_when_enabled() {
    let mut cfg = default_config();
    cfg.search.api.insert(
        "brave_api".to_string(),
        ApiProviderConfig {
            enabled: true,
            api_key_env: Some(String::new()),
            base_url: None,
        },
    );
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("api_key_env"), "got: {err}");
}

#[test]
fn api_provider_accepts_disabled_without_key_env() {
    let mut cfg = default_config();
    cfg.search.api.insert(
        "brave_api".to_string(),
        ApiProviderConfig {
            enabled: false,
            api_key_env: None,
            base_url: None,
        },
    );
    assert!(cfg.validate().is_ok());
}

#[test]
fn api_provider_rejects_invalid_base_url() {
    let mut cfg = default_config();
    cfg.search.api.insert(
        "brave_api".to_string(),
        ApiProviderConfig {
            enabled: true,
            api_key_env: Some("BRAVE_KEY".to_string()),
            base_url: Some("not a url".to_string()),
        },
    );
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("not a valid URL"), "got: {err}");
}

#[test]
fn searxng_rejects_enabled_without_base_url() {
    let mut cfg = default_config();
    cfg.search.searxng.enabled = true;
    cfg.search.searxng.base_url = None;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("base_url"), "got: {err}");
}

#[test]
fn searxng_rejects_enabled_with_empty_base_url() {
    let mut cfg = default_config();
    cfg.search.searxng.enabled = true;
    cfg.search.searxng.base_url = Some(String::new());
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("base_url"), "got: {err}");
}

#[test]
fn searxng_rejects_invalid_base_url() {
    let mut cfg = default_config();
    cfg.search.searxng.enabled = true;
    cfg.search.searxng.base_url = Some("not a url".to_string());
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("not a valid URL"), "got: {err}");
}

#[test]
fn fetch_proxy_accepts_http_socks5_credentials_and_no_proxy_hosts() {
    let cfg: AppConfig = toml::from_str(
        r#"
[fetch.proxy]
route = "proxy"
url = "socks5://proxy.example:1080"
username_env = "EGGSEARCH_PROXY_USER"
password_env = "EGGSEARCH_PROXY_PASSWORD"
no_proxy = ["localhost", ".internal.example"]
"#,
    )
    .unwrap();
    assert_eq!(cfg.fetch.proxy.route, FetchProxyMode::Proxy);
    assert!(cfg.validate().is_ok());
}

#[test]
fn fetch_proxy_direct_rejects_any_proxy_fields() {
    for text in [
        "url = \"http://proxy.example:3128\"",
        "username_env = \"PROXY_USER\"\npassword_env = \"PROXY_PASSWORD\"",
        "no_proxy = [\"localhost\"]",
    ] {
        let cfg: AppConfig = toml::from_str(&format!("[fetch.proxy]\n{text}\n")).unwrap();
        let error = cfg.validate().unwrap_err().to_string();
        assert!(error.contains("route=direct"), "got: {error}");
    }
}

#[test]
fn fetch_proxy_rejects_unconfigured_or_conflicting_routes() {
    let mut cfg = default_config();
    cfg.fetch.proxy.route = FetchProxyMode::Proxy;
    let error = cfg.validate().unwrap_err().to_string();
    assert!(error.contains("proxy_route_unconfigured"), "got: {error}");

    cfg.fetch.proxy.route = FetchProxyMode::ProxyRequired;
    cfg.fetch.proxy.url = Some("http://proxy.example:3128".into());
    cfg.fetch.proxy.no_proxy = vec!["localhost".into()];
    let error = cfg.validate().unwrap_err().to_string();
    assert!(
        error.contains("proxy_required_conflicts_with_no_proxy"),
        "got: {error}"
    );
}

#[test]
fn fetch_proxy_rejects_unsupported_urls_and_inline_credentials() {
    for (url, expected) in [
        ("socks5h://proxy.example:1080", "proxy_scheme_unsupported"),
        ("https://proxy.example:443", "proxy_scheme_unsupported"),
        ("http://user:pass@proxy.example:3128", "userinfo"),
        ("http://proxy.example:3128/path", "userinfo"),
        ("http://proxy.example:3128/?q=x", "userinfo"),
        ("http://proxy.example:0", "non-zero"),
    ] {
        let mut cfg = default_config();
        cfg.fetch.proxy.route = FetchProxyMode::Proxy;
        cfg.fetch.proxy.url = Some(url.into());
        let error = cfg.validate().unwrap_err().to_string();
        assert!(error.contains(expected), "{url}: {error}");
    }
}

#[test]
fn fetch_proxy_rejects_incomplete_credentials_and_invalid_no_proxy_entries() {
    let mut cfg = default_config();
    cfg.fetch.proxy.route = FetchProxyMode::Proxy;
    cfg.fetch.proxy.url = Some("http://proxy.example:3128".into());
    cfg.fetch.proxy.username_env = Some("PROXY_USER".into());
    let error = cfg.validate().unwrap_err().to_string();
    assert!(error.contains("configured together"), "got: {error}");

    cfg.fetch.proxy.password_env = Some("PROXY_PASSWORD".into());
    cfg.fetch.proxy.username_env = Some("PROXY USER".into());
    let error = cfg.validate().unwrap_err().to_string();
    assert!(error.contains("environment variable names"), "got: {error}");

    cfg.fetch.proxy.username_env = None;
    cfg.fetch.proxy.password_env = None;
    cfg.fetch.proxy.no_proxy = vec!["*.internal.example".into()];
    let error = cfg.validate().unwrap_err().to_string();
    assert!(error.contains("no_proxy entries"), "got: {error}");
}

#[test]
fn searxng_accepts_valid_config() {
    let mut cfg = default_config();
    cfg.search.searxng.enabled = true;
    cfg.search.searxng.base_url = Some("https://searx.example.org".to_string());
    assert!(cfg.validate().is_ok());
}

#[test]
fn mode_parse_only_off_and_live_accepted() {
    assert_eq!(Mode::parse("off").unwrap(), Mode::Off);
    assert_eq!(Mode::parse("live").unwrap(), Mode::Live);
    assert!(Mode::parse("ask").is_err());
    assert!(Mode::parse("local").is_err());
    assert!(Mode::parse("LOCAL_ONLY").is_err());
    assert!(Mode::parse("invalid").is_err());
}

#[test]
fn all_known_provider_ids_are_in_known_list() {
    for id in &[
        "duckduckgo",
        "brave",
        "startpage",
        "yahoo",
        "mojeek",
        "searxng",
        "brave_api",
        "github_code",
        "github_issues",
        "github_releases",
        "gitlab_code",
        "gitlab_issues",
        "gitlab_releases",
        "gitea_code",
        "gitea_issues",
        "gitea_releases",
        "osv",
        "github_advisory",
        "nvd",
        "cisa_kev",
        "rustsec",
        "local_workspace",
        "crates_io",
        "pypi",
        "npm_registry",
        "go_pkg",
        "maven_central",
        "nuget",
        "rubygems",
        "packagist",
        "openalex",
        "crossref",
        "semantic_scholar",
        "sourcegraph",
        "wikipedia",
        "arxiv",
        "pubmed",
        "hn_algolia",
        "github_repositories",
    ] {
        assert!(
            KNOWN_PROVIDER_IDS.contains(id),
            "provider '{id}' not in KNOWN_PROVIDER_IDS"
        );
    }
}

#[test]
fn validate_accepts_extreme_but_valid_config() {
    let mut cfg = default_config();
    cfg.search.default_max_results = 1;
    cfg.search.max_results_cap = 1;
    cfg.search.max_query_chars = 1;
    cfg.search.timeout_ms = 1;
    cfg.fetch.timeout_ms = 1;
    cfg.fetch.max_bytes = 1;
    cfg.fetch.max_chars_default = 1;
    cfg.fetch.max_chars_cap = 1;
    cfg.fetch.redirect_limit = 0;
    cfg.fetch.batch_max_items = 1;
    cfg.fetch.batch_max_items_cap = 1;
    cfg.fetch.batch_max_chars_per_item = 1;
    cfg.fetch.batch_max_total_chars = 1;
    cfg.fetch.batch_max_total_chars_cap = 1;
    cfg.fetch.batch_concurrency = 1;
    assert!(cfg.validate().is_ok());
}

#[test]
fn resolve_providers_deduplicates_explicit_override() {
    let cfg = default_config();
    let result = cfg.resolve_providers(&[
        "duckduckgo".to_string(),
        "duckduckgo".to_string(),
        "startpage".to_string(),
    ]);
    assert_eq!(
        result.unwrap(),
        vec!["duckduckgo".to_string(), "startpage".to_string()]
    );
}

#[test]
fn resolve_providers_preserves_explicit_order() {
    let cfg = default_config();
    let result = cfg
        .resolve_providers(&["yahoo".to_string(), "duckduckgo".to_string()])
        .unwrap();
    assert_eq!(result, vec!["yahoo".to_string(), "duckduckgo".to_string()]);
}

#[test]
fn resolve_providers_returns_defaults_when_empty() {
    let cfg = default_config();
    let result = cfg.resolve_providers(&[]).unwrap();
    assert_eq!(result, cfg.search.default_providers);
}

#[test]
fn fetch_limits_derived_from_config() {
    let mut cfg = default_config();
    cfg.fetch.max_bytes = 1_000_000;
    cfg.fetch.max_chars_default = 5_000;
    cfg.fetch.max_chars_cap = 20_000;
    cfg.fetch.timeout_ms = 10_000;
    cfg.fetch.redirect_limit = 3;
    cfg.fetch.allow_private_network = true;
    cfg.fetch.allow_localhost = true;
    cfg.fetch.pdf_enabled = true;
    cfg.fetch.pdf_max_pages = 10;
    cfg.fetch.pdf_max_chars_per_page = 6_000;
    cfg.fetch.pdf_max_total_chars = 30_000;
    cfg.fetch.pdf_max_bytes = 8_388_608;
    let limits = cfg.fetch_limits();
    assert_eq!(limits.max_bytes, 1_000_000);
    assert_eq!(limits.max_chars_default, 5_000);
    assert_eq!(limits.max_chars_cap, 20_000);
    assert_eq!(limits.timeout_ms, 10_000);
    assert_eq!(limits.redirect_limit, 3);
    assert!(limits.allow_private_network);
    assert!(limits.allow_localhost);
    assert!(limits.pdf_enabled);
    assert_eq!(limits.pdf_max_pages, 10);
    assert_eq!(limits.pdf_max_chars_per_page, 6_000);
    assert_eq!(limits.pdf_max_total_chars, 30_000);
    assert_eq!(limits.pdf_max_bytes, 8_388_608);
}

#[test]
fn malformed_toml_returns_error() {
    let err = toml::from_str::<AppConfig>("this is not valid toml {{{").unwrap_err();
    assert!(!err.to_string().is_empty());
}

#[test]
fn empty_toml_uses_defaults() {
    let cfg: AppConfig = toml::from_str("").unwrap();
    assert_eq!(cfg.search.mode, Mode::default());
    assert_eq!(cfg.search.default_max_results, 10);
    assert_eq!(cfg.fetch.timeout_ms, 8000);
    assert!(!cfg.local.enabled);
}

#[test]
fn empty_providers_list_rejected_by_validate_in_live_mode() {
    let mut cfg = default_config();
    cfg.search.mode = Mode::Live;
    cfg.search.default_providers.clear();
    for key in cfg.search.providers.keys().cloned().collect::<Vec<_>>() {
        cfg.search.providers.insert(key, false);
    }
    let err = cfg.validate().unwrap_err();
    assert!(
        err.to_string().contains("no traditional providers")
            || err.to_string().contains("no API providers"),
        "got: {err}"
    );
}

#[test]
fn provider_is_available_for_enabled_provider() {
    let cfg = default_config();
    assert!(cfg.provider_is_available("duckduckgo"));
    assert!(cfg.provider_is_available("brave"));
    assert!(cfg.provider_is_available("startpage"));
    assert!(cfg.provider_is_available("yahoo"));
}

#[test]
fn provider_not_available_for_disabled_provider() {
    let cfg = default_config();
    assert!(!cfg.provider_is_available("mojeek"));
    assert!(!cfg.provider_is_available("searxng"));
}

#[test]
fn provider_not_available_for_unknown_id() {
    let cfg = default_config();
    assert!(!cfg.provider_is_available("nonexistent"));
}

#[test]
fn enabled_provider_ids_excludes_disabled() {
    let mut cfg = default_config();
    cfg.search.providers.insert("brave".to_string(), false);
    let ids = cfg.enabled_provider_ids();
    assert!(!ids.contains(&"brave".to_string()));
    assert!(ids.contains(&"duckduckgo".to_string()));
}

#[test]
fn misconfigured_default_providers_lists_unknown() {
    let mut cfg = default_config();
    cfg.search.default_providers = vec!["duckduckgo".to_string(), "ghost_provider".to_string()];
    let mis = cfg.misconfigured_default_providers();
    assert!(mis.contains(&"ghost_provider".to_string()));
}

#[test]
fn fetch_user_agent_from_config() {
    let cfg = default_config();
    let ua = cfg.fetch_user_agent();
    assert!(ua.contains("eggsearch"));
}

#[test]
fn save_and_load_roundtrip_through_filesystem() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let cfg = default_config();
    cfg.save(&path).unwrap();
    let loaded = AppConfig::load(&path).unwrap();
    assert_eq!(loaded.search.mode, cfg.search.mode);
    assert_eq!(
        loaded.search.default_max_results,
        cfg.search.default_max_results
    );
    assert_eq!(loaded.fetch.timeout_ms, cfg.fetch.timeout_ms);
}

#[test]
fn save_is_atomic_and_leaves_no_staging_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let cfg = default_config();
    cfg.save(&path).unwrap();
    cfg.save(&path).unwrap();

    let entries: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(
        entries,
        vec!["config.toml".to_string()],
        "atomic save must rename the staging file into place, not leave one behind"
    );
    AppConfig::load(&path).expect("saved config must still parse");
}

#[test]
fn load_missing_file_returns_defaults() {
    let path = std::path::Path::new("/nonexistent/eggsearch_test_config.toml");
    let cfg = AppConfig::load(path).unwrap();
    assert_eq!(cfg.search.mode, Mode::default());
}

#[test]
fn search_cache_defaults_are_documented_values() {
    let cfg = default_config();
    assert_eq!(cfg.search.cache_ttl_seconds, 300);
    assert_eq!(cfg.search.cache_max_entries, 128);
    assert!(cfg.validate().is_ok());
}

#[test]
fn search_cache_fields_default_when_absent_from_toml() {
    let toml = r#"
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 8000
default_providers = ["duckduckgo"]
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert_eq!(cfg.search.cache_ttl_seconds, 300);
    assert_eq!(cfg.search.cache_max_entries, 128);
}

#[test]
fn zero_cache_ttl_disables_the_cache_and_validates() {
    let mut config = AppConfig::default();
    config.search.cache_ttl_seconds = 0;
    assert!(config.validate().is_ok());

    let parsed: AppConfig = toml::from_str(
        r#"
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 8000
default_providers = ["duckduckgo"]
cache_ttl_seconds = 0
"#,
    )
    .unwrap();
    assert_eq!(parsed.search.cache_ttl_seconds, 0);
}

#[test]
fn cache_ttl_upper_bound_is_enforced() {
    let mut config = AppConfig::default();
    config.search.cache_ttl_seconds = 86_400;
    assert!(config.validate().is_ok());

    config.search.cache_ttl_seconds = 86_401;
    let err = config.validate().expect_err("expected ttl failure");
    assert!(err.to_string().contains("cache_ttl_seconds"), "got: {err}");
}

#[test]
fn cache_max_entries_bounds_are_enforced() {
    let mut config = AppConfig::default();

    config.search.cache_max_entries = 1;
    assert!(config.validate().is_ok());

    config.search.cache_max_entries = 4096;
    assert!(config.validate().is_ok());

    config.search.cache_max_entries = 0;
    let err = config.validate().expect_err("expected lower-bound failure");
    assert!(err.to_string().contains("cache_max_entries"), "got: {err}");

    config.search.cache_max_entries = 4097;
    let err = config.validate().expect_err("expected upper-bound failure");
    assert!(err.to_string().contains("cache_max_entries"), "got: {err}");
}

#[test]
fn search_cache_fields_round_trip() {
    let mut config = AppConfig::default();
    config.search.cache_ttl_seconds = 42;
    config.search.cache_max_entries = 7;
    let text = toml::to_string(&config).unwrap();
    let parsed: AppConfig = toml::from_str(&text).unwrap();
    assert_eq!(parsed.search.cache_ttl_seconds, 42);
    assert_eq!(parsed.search.cache_max_entries, 7);
}

#[test]
fn intent_routing_defaults_ship_apply_with_two_extra_providers() {
    use eggsearch::core::config::{IntentRoutingMode, RoutingSection};

    let defaults = RoutingSection::default();
    assert_eq!(defaults.intent_mode, IntentRoutingMode::Apply);
    assert_eq!(defaults.intent_mode.as_str(), "apply");
    assert_eq!(defaults.max_extra_providers, 2);

    let config = AppConfig::default();
    assert_eq!(config.search.routing.intent_mode, IntentRoutingMode::Apply);
    assert_eq!(config.search.routing.max_extra_providers, 2);
    assert!(config.validate().is_ok());
}

#[test]
fn intent_routing_unknown_mode_is_a_parse_error_naming_the_variants() {
    let toml = r#"
[search]
mode = "live"

[search.routing]
intent_mode = "sometimes"
"#;
    let err = toml::from_str::<AppConfig>(toml).unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains("invalid intent_mode `sometimes`"),
        "got: {message}"
    );
    assert!(message.contains("off, apply"), "got: {message}");
}

#[test]
fn intent_routing_mode_accepts_both_variants() {
    use eggsearch::core::config::IntentRoutingMode;

    for (raw, expected) in [
        ("off", IntentRoutingMode::Off),
        ("apply", IntentRoutingMode::Apply),
    ] {
        let toml = format!(
            "[search]\nmode = \"live\"\ndefault_max_results = 10\nmax_results_cap = 50\nmax_query_chars = 512\ntimeout_ms = 8000\ndefault_providers = [\"duckduckgo\"]\n\n[search.routing]\nintent_mode = \"{raw}\"\n"
        );
        let cfg: AppConfig = toml::from_str(&toml).unwrap();
        assert_eq!(cfg.search.routing.intent_mode, expected);
        assert_eq!(cfg.search.routing.intent_mode.as_str(), raw);
    }
}

#[test]
fn intent_routing_max_extra_providers_bound_is_enforced() {
    let mut config = AppConfig::default();
    for value in [0usize, 1, 2, 3, 4] {
        config.search.routing.max_extra_providers = value;
        assert!(config.validate().is_ok(), "value {value} should validate");
    }
    config.search.routing.max_extra_providers = 5;
    let err = config.validate().expect_err("expected upper-bound failure");
    assert!(
        err.to_string()
            .contains("[search.routing].max_extra_providers"),
        "got: {err}"
    );
    assert!(err.to_string().contains("between 0 and 4"), "got: {err}");
}

#[test]
fn config_without_routing_table_inherits_the_shipped_default() {
    let toml = r#"
[search]
mode = "live"
default_max_results = 10
max_results_cap = 50
max_query_chars = 512
timeout_ms = 8000
default_providers = ["duckduckgo"]

[search.providers]
duckduckgo = true
"#;
    let cfg: AppConfig = toml::from_str(toml).unwrap();
    assert_eq!(cfg.search.routing.intent_mode.as_str(), "apply");
    assert_eq!(cfg.search.routing.max_extra_providers, 2);
    assert!(cfg.validate().is_ok());
}

#[test]
fn intent_routing_table_round_trips_through_save_shape() {
    use eggsearch::core::config::IntentRoutingMode;

    let mut config = AppConfig::default();
    config.search.routing.intent_mode = IntentRoutingMode::Apply;
    config.search.routing.max_extra_providers = 4;
    let text = toml::to_string(&config).unwrap();
    assert!(text.contains("intent_mode = \"apply\""), "got: {text}");
    let parsed: AppConfig = toml::from_str(&text).unwrap();
    assert_eq!(parsed.search.routing.intent_mode, IntentRoutingMode::Apply);
    assert_eq!(parsed.search.routing.max_extra_providers, 4);
    assert!(parsed.validate().is_ok());
}

#[test]
fn mcp_tasks_defaults_to_disabled_with_bounded_limits() {
    let tasks = AppConfig::default().mcp.tasks;
    assert!(!tasks.enabled);
    assert_eq!(tasks.ttl_ms, 300_000);
    assert_eq!(tasks.max_concurrent, 4);
    assert_eq!(tasks.poll_interval_ms, 1_000);
    assert!(AppConfig::default().validate().is_ok());
}

#[test]
fn mcp_tasks_parses_from_toml_without_disturbing_existing_configs() {
    let config: AppConfig = toml::from_str(
        "[mcp.tasks]\nenabled = true\nttl_ms = 60000\nmax_concurrent = 2\npoll_interval_ms = 500\n",
    )
    .expect("parses");
    assert!(config.mcp.tasks.enabled);
    assert_eq!(config.mcp.tasks.ttl_ms, 60_000);
    assert_eq!(config.mcp.tasks.max_concurrent, 2);
    assert_eq!(config.mcp.tasks.poll_interval_ms, 500);
    assert_eq!(config.mcp.brief_max_chars, 8_000);
    assert!(config.validate().is_ok());
}

#[test]
fn mcp_tasks_bounds_are_enforced() {
    let mut config = AppConfig::default();
    config.mcp.tasks.enabled = true;

    config.mcp.tasks.ttl_ms = 999;
    assert!(config.validate().is_err());
    config.mcp.tasks.ttl_ms = 3_600_001;
    assert!(config.validate().is_err());
    config.mcp.tasks.ttl_ms = 3_600_000;
    assert!(config.validate().is_ok());

    config.mcp.tasks.max_concurrent = 0;
    assert!(config.validate().is_err());
    config.mcp.tasks.max_concurrent = 17;
    assert!(config.validate().is_err());
    config.mcp.tasks.max_concurrent = 16;
    assert!(config.validate().is_ok());

    config.mcp.tasks.poll_interval_ms = 249;
    assert!(config.validate().is_err());
    config.mcp.tasks.poll_interval_ms = 10_001;
    assert!(config.validate().is_err());
    config.mcp.tasks.poll_interval_ms = 10_000;
    assert!(config.validate().is_ok());
}

#[test]
fn validate_rejects_browser_idle_timeout_below_floor() {
    let mut cfg = default_config();
    cfg.fetch.browser.idle_timeout_ms = eggsearch::core::config::MIN_BROWSER_IDLE_TIMEOUT_MS - 1;
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("idle_timeout_ms"));
}

#[test]
fn operator_cutoff_config_rejects_trailing_date_and_loads_exact_spelling() {
    for (date, precision) in [
        ("2025-06-01xyz", "day"),
        ("2025-06-01T00:00:00Z", "day"),
        ("-001-01-01", "day"),
        ("0000-01-01", "day"),
        ("2025-06x", "month"),
        ("-001-01", "month"),
        ("0000-01", "month"),
        ("+123", "year"),
        ("-001", "year"),
        ("0000", "year"),
    ] {
        let toml = format!(
            "[knowledge_delta.cutoffs.example-model]\ndate = \"{date}\"\nprecision = \"{precision}\"\nsource = \"operator\"\n"
        );
        let cfg: AppConfig = toml::from_str(&toml).expect("operator cutoff parses");
        let err = cfg.validate().unwrap_err();
        assert!(
            err.to_string().contains(&format!(
                "[knowledge_delta.cutoffs.example-model] date does not match precision {precision}"
            )),
            "{date:?}: {err}"
        );
    }
    for (date, precision, expected) in [
        ("2025-06-01", "day", "2025-06-01"),
        (" 2025-06 ", "month", "2025-06"),
        ("2025", "year", "2025"),
        ("\\t2025-06-01\\n", "day", "2025-06-01"),
        ("\\n2025-06\\t", "month", "2025-06"),
        ("\\t2025\\n", "year", "2025"),
        ("0001-01-01", "day", "0001-01-01"),
        ("9999-12-31", "day", "9999-12-31"),
        ("0001-01", "month", "0001-01"),
        ("9999-12", "month", "9999-12"),
        ("0001", "year", "0001"),
        ("9999", "year", "9999"),
    ] {
        let toml = format!(
            "[knowledge_delta.cutoffs.example-model]\ndate = \"{date}\"\nprecision = \"{precision}\"\nsource = \"operator\"\n"
        );
        let cfg: AppConfig = toml::from_str(&toml).expect("operator cutoff parses");
        cfg.validate().expect("exact date spelling loads");
        let resolved = resolve_cutoff(
            Some("example-model"),
            None,
            &cfg.knowledge_delta.cutoffs,
            eggsearch::meta::knowledge_delta::bundled_cutoff_snapshot(),
            None,
            CutoffPolicy::UpperBound,
        )
        .expect("operator cutoff resolves");
        assert_eq!(resolved.origin, CutoffOrigin::Operator);
        assert_eq!(
            resolved.date.precision,
            DatePrecision::parse(precision).expect("known precision")
        );
        assert_eq!(resolved.date.normalized().as_deref(), Some(expected));
    }
    let toml = "[knowledge_delta.cutoffs.unknown-precision-model]\ndate = \"\"\nprecision = \"unknown\"\nsource = \"operator unknown\"\nverified_at = \"2026-12-16\"\n";
    let cfg: AppConfig = toml::from_str(toml).expect("operator unknown cutoff parses");
    cfg.validate()
        .expect("operator unknown cutoff loads without a date");
    let resolved = resolve_cutoff(
        Some("unknown-precision-model"),
        None,
        &cfg.knowledge_delta.cutoffs,
        eggsearch::meta::knowledge_delta::bundled_cutoff_snapshot(),
        None,
        CutoffPolicy::UpperBound,
    )
    .expect("operator unknown cutoff resolves");
    assert_eq!(resolved.origin, CutoffOrigin::Operator);
    assert_eq!(resolved.date.precision, DatePrecision::Unknown);
    assert_eq!(resolved.date.year, 0);
    assert_eq!(resolved.date.normalized(), None);
    assert_eq!(resolved.source, "operator unknown");
    assert_eq!(resolved.verified_at.as_deref(), Some("2026-12-16"));
}

#[test]
fn validate_rejects_unknown_browser_policy() {
    let mut cfg = default_config();
    cfg.fetch.browser.policy = "sometimes".to_string();
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("browser.policy"));
}

#[test]
fn validate_accepts_both_browser_resource_policies() {
    let mut cfg = default_config();
    for spelling in ["full", "text_only"] {
        cfg.fetch.browser.resource_policy = spelling.to_string();
        cfg.validate().expect("resource policy parses");
    }
}

#[test]
fn validate_rejects_unknown_browser_resource_policy() {
    let mut cfg = default_config();
    cfg.fetch.browser.resource_policy = "images_only".to_string();
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("resource_policy"));
}

#[test]
fn validate_bounds_browser_js_heap() {
    let mut cfg = default_config();
    cfg.fetch.browser.js_heap_mb = Some(eggsearch::core::config::MIN_BROWSER_JS_HEAP_MB - 1);
    let err = cfg.validate().unwrap_err();
    assert!(err.to_string().contains("js_heap_mb"));
    cfg.fetch.browser.js_heap_mb = Some(eggsearch::core::config::MAX_BROWSER_JS_HEAP_MB + 1);
    assert!(cfg.validate().is_err());
    cfg.fetch.browser.js_heap_mb = Some(eggsearch::core::config::MIN_BROWSER_JS_HEAP_MB);
    cfg.validate().expect("the floor is accepted");
}

#[test]
fn browser_resource_posture_parses_from_toml() {
    let toml = r#"
[fetch.browser]
resource_policy = "text_only"
js_heap_mb = 512
"#;
    let cfg: AppConfig = toml::from_str(toml).expect("resource posture parses");
    assert_eq!(cfg.fetch.browser.resource_policy, "text_only");
    assert_eq!(cfg.fetch.browser.js_heap_mb, Some(512));
    cfg.validate().expect("resource posture validates");
}

#[test]
fn search_section_with_only_timeout_keeps_built_in_providers() {
    let toml = r#"
[search]
timeout_ms = 12000
"#;
    let cfg: AppConfig = toml::from_str(toml).expect("partial search section parses");
    assert_eq!(cfg.search.timeout_ms, 12000);
    assert_eq!(cfg.search.mode, Mode::Live);
    assert_eq!(cfg.search.default_max_results, 10);
    assert_eq!(cfg.search.max_results_cap, 50);
    assert_eq!(cfg.search.max_query_chars, 512);
    assert_eq!(
        cfg.search.default_providers,
        vec!["duckduckgo", "brave", "yahoo"]
    );
    assert_eq!(cfg.search.providers.get("duckduckgo"), Some(&true));
    assert_eq!(cfg.search.providers.get("startpage"), Some(&true));
    assert_eq!(cfg.search.providers.get("mojeek"), Some(&false));
    cfg.validate().expect("inherited defaults validate");
}

#[test]
fn routing_table_alone_parses_with_search_defaults() {
    let toml = r#"
[search.routing]
intent_mode = "apply"
max_extra_providers = 1
"#;
    let cfg: AppConfig = toml::from_str(toml).expect("routing alone parses");
    assert_eq!(
        cfg.search.default_providers,
        vec!["duckduckgo", "brave", "yahoo"]
    );
    cfg.validate().expect("routing alone validates");
}

#[test]
fn explicit_empty_provider_table_is_not_repopulated() {
    let toml = r#"
[search.providers]
"#;
    let cfg: AppConfig = toml::from_str(toml).expect("explicit empty table parses");
    assert!(
        cfg.search.providers.is_empty(),
        "an explicitly present empty provider table must stay empty"
    );
    let err = cfg.validate().unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains("no traditional providers") || message.contains("no API providers"),
        "got: {message}"
    );
}
