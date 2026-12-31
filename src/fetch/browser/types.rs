use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::classify::FetchDisposition;

pub const MAX_STARTUP_TIMEOUT_MS: u64 = crate::core::config::MAX_BROWSER_STARTUP_TIMEOUT_MS;
pub const MAX_NAVIGATION_TIMEOUT_MS: u64 = crate::core::config::MAX_BROWSER_NAVIGATION_TIMEOUT_MS;
pub const MAX_POST_LOAD_WAIT_MS: u64 = crate::core::config::MAX_BROWSER_POST_LOAD_WAIT_MS;
pub const MAX_VERIFICATION_WAIT_MS: u64 = crate::core::config::MAX_BROWSER_VERIFICATION_WAIT_MS;
pub const MAX_MAX_REQUESTS: usize = crate::core::config::MAX_BROWSER_REQUESTS;
pub const MAX_MAX_DOM_BYTES: usize = crate::core::config::MAX_BROWSER_DOM_BYTES;
pub const MAX_GLOBAL_CONCURRENCY: usize = crate::core::config::MAX_BROWSER_GLOBAL_CONCURRENCY;
pub const MAX_PER_ORIGIN_CONCURRENCY: usize =
    crate::core::config::MAX_BROWSER_PER_ORIGIN_CONCURRENCY;

pub const DEFAULT_STARTUP_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_NAVIGATION_TIMEOUT_MS: u64 = 20_000;
pub const DEFAULT_POST_LOAD_WAIT_MS: u64 = 1_500;
pub const DEFAULT_VERIFICATION_WAIT_MS: u64 = 10_000;
pub const DEFAULT_MAX_REQUESTS: usize = 100;
pub const DEFAULT_IDLE_TIMEOUT_MS: u64 = crate::core::config::DEFAULT_BROWSER_IDLE_TIMEOUT_MS;
pub const MIN_IDLE_TIMEOUT_MS: u64 = crate::core::config::MIN_BROWSER_IDLE_TIMEOUT_MS;
pub const DEFAULT_MAX_DOM_BYTES: usize = 4_000_000;
pub const DEFAULT_GLOBAL_CONCURRENCY: usize = 1;
pub const DEFAULT_PER_ORIGIN_CONCURRENCY: usize = 1;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RenderPolicy {
    #[default]
    HttpOnly,
    Auto,
    Browser,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourcePolicy {
    #[default]
    Full,
    TextOnly,
}

impl ResourcePolicy {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::TextOnly => "text_only",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlockedResourceCounters {
    pub images: u64,
    pub media: u64,
    pub fonts: u64,
}

impl BlockedResourceCounters {
    #[must_use]
    pub fn total(&self) -> u64 {
        self.images + self.media + self.fonts
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchTransportKind {
    Http,
    Browser,
}

#[derive(Clone, Debug, Default)]
pub struct TransportTiming {
    pub dns_ms: u64,
    pub connect_ms: u64,
    pub tls_ms: u64,
    pub server_ms: u64,
    pub total_ms: u64,
}

#[derive(Clone, Debug)]
pub struct TransportResponse {
    pub transport: FetchTransportKind,
    pub requested_url: String,
    pub final_url: String,
    pub status: Option<u16>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub content_type: Option<String>,
    pub redirects: Vec<String>,
    pub timing: TransportTiming,
    pub classification: Option<FetchDisposition>,
}

#[derive(Clone, Debug)]
pub struct BrowserDiscovery {
    pub path: PathBuf,
    pub family: BrowserFamily,
    pub version: String,
    pub source: BrowserSource,
    pub headed_capable: bool,
}

impl BrowserDiscovery {
    #[must_use]
    pub fn is_headless_only(&self) -> bool {
        !self.headed_capable
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrowserFamily {
    Chrome,
    Chromium,
    HeadlessShell,
    Unknown(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrowserSlot {
    Render,
    Headed,
}

impl BrowserSlot {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Render => "render",
            Self::Headed => "headed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrowserSource {
    Configured,
    AutoDiscovered,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrowserConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_render_policy")]
    pub policy: RenderPolicy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable: Option<String>,
    #[serde(default = "default_startup_timeout_ms")]
    pub startup_timeout_ms: u64,
    #[serde(default = "default_navigation_timeout_ms")]
    pub navigation_timeout_ms: u64,
    #[serde(default = "default_post_load_wait_ms")]
    pub post_load_wait_ms: u64,
    #[serde(default = "default_verification_wait_ms")]
    pub verification_wait_ms: u64,
    #[serde(default = "default_max_requests")]
    pub max_requests: usize,
    #[serde(default = "default_max_dom_bytes")]
    pub max_dom_bytes: usize,
    #[serde(default = "default_global_concurrency")]
    pub global_concurrency: usize,
    #[serde(default = "default_per_origin_concurrency")]
    pub per_origin_concurrency: usize,
    #[serde(default = "default_block_media")]
    pub block_media: bool,
    #[serde(default)]
    pub resource_policy: ResourcePolicy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub js_heap_mb: Option<u32>,
    #[serde(default)]
    pub persistent_profiles: PersistentBrowserProfilesConfig,
}

fn default_render_policy() -> RenderPolicy {
    RenderPolicy::HttpOnly
}
fn default_startup_timeout_ms() -> u64 {
    DEFAULT_STARTUP_TIMEOUT_MS
}
fn default_navigation_timeout_ms() -> u64 {
    DEFAULT_NAVIGATION_TIMEOUT_MS
}
fn default_post_load_wait_ms() -> u64 {
    DEFAULT_POST_LOAD_WAIT_MS
}
fn default_verification_wait_ms() -> u64 {
    DEFAULT_VERIFICATION_WAIT_MS
}
fn default_max_requests() -> usize {
    DEFAULT_MAX_REQUESTS
}
fn default_max_dom_bytes() -> usize {
    DEFAULT_MAX_DOM_BYTES
}
fn default_global_concurrency() -> usize {
    DEFAULT_GLOBAL_CONCURRENCY
}
fn default_per_origin_concurrency() -> usize {
    DEFAULT_PER_ORIGIN_CONCURRENCY
}
fn default_block_media() -> bool {
    true
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            policy: RenderPolicy::default(),
            executable: None,
            startup_timeout_ms: DEFAULT_STARTUP_TIMEOUT_MS,
            navigation_timeout_ms: DEFAULT_NAVIGATION_TIMEOUT_MS,
            post_load_wait_ms: DEFAULT_POST_LOAD_WAIT_MS,
            verification_wait_ms: DEFAULT_VERIFICATION_WAIT_MS,
            max_requests: DEFAULT_MAX_REQUESTS,
            max_dom_bytes: DEFAULT_MAX_DOM_BYTES,
            global_concurrency: DEFAULT_GLOBAL_CONCURRENCY,
            per_origin_concurrency: DEFAULT_PER_ORIGIN_CONCURRENCY,
            block_media: true,
            resource_policy: ResourcePolicy::Full,
            js_heap_mb: None,
            persistent_profiles: PersistentBrowserProfilesConfig::default(),
        }
    }
}

impl BrowserConfig {
    /// Browser settings from `[fetch.browser]`; unknown render policies default to `http_only`.
    #[must_use]
    pub fn from_settings(settings: &crate::core::config::FetchBrowserSection) -> Self {
        let policy: RenderPolicy =
            serde_json::from_value(serde_json::Value::String(settings.policy.clone()))
                .unwrap_or_default();
        let resource_policy: ResourcePolicy =
            serde_json::from_value(serde_json::Value::String(settings.resource_policy.clone()))
                .unwrap_or_default();
        Self {
            enabled: settings.enabled,
            policy,
            executable: settings.executable.clone(),
            startup_timeout_ms: settings.startup_timeout_ms,
            navigation_timeout_ms: settings.navigation_timeout_ms,
            post_load_wait_ms: settings.post_load_wait_ms,
            verification_wait_ms: settings.verification_wait_ms,
            max_requests: settings.max_requests,
            max_dom_bytes: settings.max_dom_bytes,
            global_concurrency: settings.global_concurrency,
            per_origin_concurrency: settings.per_origin_concurrency,
            block_media: settings.block_media,
            resource_policy,
            js_heap_mb: settings.js_heap_mb,
            persistent_profiles: settings.persistent_profiles.clone(),
        }
    }

    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        if self.startup_timeout_ms > MAX_STARTUP_TIMEOUT_MS {
            errors.push(format!(
                "startup_timeout_ms {} exceeds maximum {}",
                self.startup_timeout_ms, MAX_STARTUP_TIMEOUT_MS
            ));
        }
        if self.navigation_timeout_ms > MAX_NAVIGATION_TIMEOUT_MS {
            errors.push(format!(
                "navigation_timeout_ms {} exceeds maximum {}",
                self.navigation_timeout_ms, MAX_NAVIGATION_TIMEOUT_MS
            ));
        }
        if self.post_load_wait_ms > MAX_POST_LOAD_WAIT_MS {
            errors.push(format!(
                "post_load_wait_ms {} exceeds maximum {}",
                self.post_load_wait_ms, MAX_POST_LOAD_WAIT_MS
            ));
        }
        if self.verification_wait_ms > MAX_VERIFICATION_WAIT_MS {
            errors.push(format!(
                "verification_wait_ms {} exceeds maximum {}",
                self.verification_wait_ms, MAX_VERIFICATION_WAIT_MS
            ));
        }
        if self.max_requests > MAX_MAX_REQUESTS {
            errors.push(format!(
                "max_requests {} exceeds maximum {}",
                self.max_requests, MAX_MAX_REQUESTS
            ));
        }
        if self.max_dom_bytes > MAX_MAX_DOM_BYTES {
            errors.push(format!(
                "max_dom_bytes {} exceeds maximum {}",
                self.max_dom_bytes, MAX_MAX_DOM_BYTES
            ));
        }
        if self.global_concurrency == 0 {
            errors.push("global_concurrency must be > 0".to_string());
        }
        if self.global_concurrency > MAX_GLOBAL_CONCURRENCY {
            errors.push(format!(
                "global_concurrency {} exceeds maximum {}",
                self.global_concurrency, MAX_GLOBAL_CONCURRENCY
            ));
        }
        if self.per_origin_concurrency == 0 {
            errors.push("per_origin_concurrency must be > 0".to_string());
        }
        if self.per_origin_concurrency > MAX_PER_ORIGIN_CONCURRENCY {
            errors.push(format!(
                "per_origin_concurrency {} exceeds maximum {}",
                self.per_origin_concurrency, MAX_PER_ORIGIN_CONCURRENCY
            ));
        }
        if let Some(mb) = self.js_heap_mb {
            if !(MIN_JS_HEAP_MB..=MAX_JS_HEAP_MB).contains(&mb) {
                errors.push(format!(
                    "js_heap_mb {mb} must be between {MIN_JS_HEAP_MB} and {MAX_JS_HEAP_MB}"
                ));
            }
        }
        if self.persistent_profiles.profile_process_timeout_ms > MAX_PROFILE_PROCESS_TIMEOUT_MS {
            errors.push(format!(
                "persistent_profiles.profile_process_timeout_ms {} exceeds maximum {}",
                self.persistent_profiles.profile_process_timeout_ms, MAX_PROFILE_PROCESS_TIMEOUT_MS
            ));
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    pub fn with_clamped_values(self) -> Self {
        Self {
            startup_timeout_ms: self.startup_timeout_ms.min(MAX_STARTUP_TIMEOUT_MS),
            navigation_timeout_ms: self.navigation_timeout_ms.min(MAX_NAVIGATION_TIMEOUT_MS),
            post_load_wait_ms: self.post_load_wait_ms.min(MAX_POST_LOAD_WAIT_MS),
            verification_wait_ms: self.verification_wait_ms.min(MAX_VERIFICATION_WAIT_MS),
            max_requests: self.max_requests.min(MAX_MAX_REQUESTS),
            max_dom_bytes: self.max_dom_bytes.min(MAX_MAX_DOM_BYTES),
            global_concurrency: self.global_concurrency.min(MAX_GLOBAL_CONCURRENCY),
            per_origin_concurrency: self.per_origin_concurrency.min(MAX_PER_ORIGIN_CONCURRENCY),
            js_heap_mb: self
                .js_heap_mb
                .map(|mb| mb.clamp(MIN_JS_HEAP_MB, MAX_JS_HEAP_MB)),
            persistent_profiles: PersistentBrowserProfilesConfig {
                profile_process_timeout_ms: self
                    .persistent_profiles
                    .profile_process_timeout_ms
                    .min(MAX_PROFILE_PROCESS_TIMEOUT_MS),
                ..self.persistent_profiles
            },
            ..self
        }
    }

    pub fn check_availability(&self, discovery: Option<&BrowserDiscovery>) -> BrowserAvailability {
        if !self.enabled {
            return BrowserAvailability::BrowserDisabled;
        }
        match discovery {
            None => BrowserAvailability::AutoDiscoveryFailed,
            Some(disc) => BrowserAvailability::Available {
                discovery: disc.clone(),
            },
        }
    }
}

pub const MIN_JS_HEAP_MB: u32 = crate::core::config::MIN_BROWSER_JS_HEAP_MB;
pub const MAX_JS_HEAP_MB: u32 = crate::core::config::MAX_BROWSER_JS_HEAP_MB;

pub const DEFAULT_PROFILE_PROCESS_TIMEOUT_MS: u64 =
    crate::core::config::DEFAULT_PROFILE_PROCESS_TIMEOUT_MS;
pub const MAX_PROFILE_PROCESS_TIMEOUT_MS: u64 = crate::core::config::MAX_PROFILE_PROCESS_TIMEOUT_MS;

pub use crate::core::config::PersistentBrowserProfilesConfig;

#[derive(Clone, Debug)]
pub struct ManualInteractionRequired {
    pub origin: String,
    pub reason: ManualInteractionReason,
    pub browser_profile_supported: bool,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManualInteractionReason {
    InteractiveChallenge,
    TurnstileCaptcha,
    OtherVerificationRequired,
}

#[derive(Clone, Debug)]
pub enum BrowserAvailability {
    FeatureNotCompiled,
    BrowserDisabled,
    ExplicitExecutableInvalid,
    AutoDiscoveryFailed,
    Available { discovery: BrowserDiscovery },
    StartupFailed(String),
}

impl BrowserAvailability {
    pub fn is_available(&self) -> bool {
        matches!(self, BrowserAvailability::Available { .. })
    }
}

#[derive(Clone, Debug)]
pub enum BrowserDiscoveryState {
    Available(BrowserDiscovery),
    ExplicitPathInvalid { path: String },
    NotHeadedCapable { path: String },
    NotFound,
    VersionUnrecognized { version: String },
    ProbeFailed { path: String, reason: String },
}

#[derive(Clone, Debug)]
pub struct BrowserSlots {
    pub render: BrowserDiscoveryState,
    pub headed: BrowserDiscoveryState,
}

impl BrowserSlots {
    #[must_use]
    pub fn render(&self) -> Option<&BrowserDiscovery> {
        self.render.discovery()
    }

    #[must_use]
    pub fn headed(&self) -> Option<&BrowserDiscovery> {
        self.headed.discovery()
    }
}

impl BrowserDiscoveryState {
    pub fn is_available(&self) -> bool {
        matches!(self, BrowserDiscoveryState::Available { .. })
    }

    pub fn discovery(&self) -> Option<&BrowserDiscovery> {
        match self {
            BrowserDiscoveryState::Available(d) => Some(d),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_map_to_the_browser_configuration() {
        let mut settings = crate::core::config::FetchBrowserSection {
            enabled: true,
            ..Default::default()
        };
        for (spelling, expected) in [
            ("http_only", RenderPolicy::HttpOnly),
            ("auto", RenderPolicy::Auto),
            ("browser", RenderPolicy::Browser),
            ("render", RenderPolicy::HttpOnly),
        ] {
            settings.policy = spelling.to_string();
            let config = BrowserConfig::from_settings(&settings);
            assert_eq!(config.policy, expected, "policy {spelling}");
            assert!(config.enabled);
        }
        settings.policy = "auto".to_string();
        settings.enabled = false;
        assert!(
            !BrowserConfig::from_settings(&settings).enabled,
            "the operator's enable flag is carried, not assumed"
        );
    }

    #[test]
    fn resource_policy_maps_from_settings() {
        let mut settings = crate::core::config::FetchBrowserSection::default();
        for (spelling, expected) in [
            ("full", ResourcePolicy::Full),
            ("text_only", ResourcePolicy::TextOnly),
            ("everything", ResourcePolicy::Full),
        ] {
            settings.resource_policy = spelling.to_string();
            assert_eq!(
                BrowserConfig::from_settings(&settings).resource_policy,
                expected,
                "policy {spelling}"
            );
        }
    }

    #[test]
    fn js_heap_bounds_are_validated_and_clamped() {
        let low = BrowserConfig {
            js_heap_mb: Some(MIN_JS_HEAP_MB - 1),
            ..Default::default()
        };
        assert!(low.validate().is_err());
        let high = BrowserConfig {
            js_heap_mb: Some(MAX_JS_HEAP_MB + 1),
            ..Default::default()
        };
        assert!(high.validate().is_err());
        let clamped = BrowserConfig {
            js_heap_mb: Some(1),
            ..Default::default()
        }
        .with_clamped_values();
        assert_eq!(clamped.js_heap_mb, Some(MIN_JS_HEAP_MB));
        assert!(clamped.validate().is_ok());
    }

    #[test]
    fn default_config_passes_validation() {
        let cfg = BrowserConfig::default();
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn config_with_valid_values_passes() {
        let cfg = BrowserConfig {
            startup_timeout_ms: 5_000,
            navigation_timeout_ms: 10_000,
            post_load_wait_ms: 500,
            verification_wait_ms: 5_000,
            max_requests: 50,
            max_dom_bytes: 1_000_000,
            global_concurrency: 2,
            per_origin_concurrency: 2,
            ..Default::default()
        };
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn config_with_excessive_values_fails() {
        let cfg = BrowserConfig {
            startup_timeout_ms: MAX_STARTUP_TIMEOUT_MS + 1,
            navigation_timeout_ms: MAX_NAVIGATION_TIMEOUT_MS + 1,
            post_load_wait_ms: MAX_POST_LOAD_WAIT_MS + 1,
            verification_wait_ms: MAX_VERIFICATION_WAIT_MS + 1,
            max_requests: MAX_MAX_REQUESTS + 1,
            max_dom_bytes: MAX_MAX_DOM_BYTES + 1,
            global_concurrency: MAX_GLOBAL_CONCURRENCY + 1,
            per_origin_concurrency: MAX_PER_ORIGIN_CONCURRENCY + 1,
            ..Default::default()
        };
        let errors = cfg.validate().unwrap_err();
        assert_eq!(errors.len(), 8);
    }

    #[test]
    fn with_clamped_values_caps_excessive_config() {
        let cfg = BrowserConfig {
            startup_timeout_ms: u64::MAX,
            navigation_timeout_ms: u64::MAX,
            post_load_wait_ms: u64::MAX,
            verification_wait_ms: u64::MAX,
            max_requests: usize::MAX,
            max_dom_bytes: usize::MAX,
            global_concurrency: usize::MAX,
            per_origin_concurrency: usize::MAX,
            ..Default::default()
        };
        let clamped = cfg.with_clamped_values();
        assert_eq!(clamped.startup_timeout_ms, MAX_STARTUP_TIMEOUT_MS);
        assert_eq!(clamped.navigation_timeout_ms, MAX_NAVIGATION_TIMEOUT_MS);
        assert_eq!(clamped.post_load_wait_ms, MAX_POST_LOAD_WAIT_MS);
        assert_eq!(clamped.verification_wait_ms, MAX_VERIFICATION_WAIT_MS);
        assert_eq!(clamped.max_requests, MAX_MAX_REQUESTS);
        assert_eq!(clamped.max_dom_bytes, MAX_MAX_DOM_BYTES);
        assert_eq!(clamped.global_concurrency, MAX_GLOBAL_CONCURRENCY);
        assert_eq!(clamped.per_origin_concurrency, MAX_PER_ORIGIN_CONCURRENCY);
        assert!(clamped.validate().is_ok());
    }

    #[test]
    fn zero_concurrency_fails_validation() {
        let zero_global = BrowserConfig {
            global_concurrency: 0,
            ..Default::default()
        };
        assert!(zero_global
            .validate()
            .unwrap_err()
            .iter()
            .any(|error| error.contains("global_concurrency")));

        let zero_origin = BrowserConfig {
            per_origin_concurrency: 0,
            ..Default::default()
        };
        assert!(zero_origin
            .validate()
            .unwrap_err()
            .iter()
            .any(|error| error.contains("per_origin_concurrency")));
    }
}
