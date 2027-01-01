use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};

use tokio::sync::{Mutex, RwLock};

use super::intercept::ResourceClass;
use super::types::{
    BlockedResourceCounters, BrowserConfig, BrowserDiscovery, DEFAULT_IDLE_TIMEOUT_MS,
};

#[derive(Clone, Debug)]
enum BrowserExecutionMode {
    AnonymousEphemeral,
    PersistentProfile { user_data_dir: PathBuf },
}

#[derive(Clone, Copy, Debug)]
enum CloseReason {
    Explicit,
    Idle,
    SessionCap,
}

pub struct RenderFinishGuard<'a> {
    lifecycle: &'a Arc<BrowserLifecycle>,
    gate: Option<tokio::sync::RwLockReadGuard<'a, ()>>,
    armed: bool,
}

impl RenderFinishGuard<'_> {
    pub(crate) async fn complete(mut self) {
        if let Some(gate) = self.gate.take() {
            self.lifecycle.finish_render(gate).await;
        }
        self.armed = false;
    }
}

impl Drop for RenderFinishGuard<'_> {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        self.armed = false;
        if let Some(gate) = self.gate.take() {
            drop(gate);
        }
        let lifecycle = Arc::clone(self.lifecycle);
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(async move {
                lifecycle.finish_render_accounting().await;
            });
        } else {
            lifecycle.touch();
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BrowserLifecycleStatus {
    pub resident: bool,
    pub session_launches: u64,
    pub renders: u64,
    pub idle_teardowns: u64,
    pub session_cap_teardowns: u64,
    pub blocked_subresources: BlockedResourceCounters,
}

pub struct BrowserLifecycle {
    discovery: Option<BrowserDiscovery>,
    config: BrowserConfig,
    mode: BrowserExecutionMode,
    browser: Mutex<Option<Arc<chromiumoxide::Browser>>>,
    handler_handle: Mutex<Option<tokio::task::JoinHandle<()>>>,
    restart_state: Mutex<RestartState>,
    user_data_dir: Mutex<Option<PathBuf>>,
    idle_timeout: Duration,
    last_activity: StdMutex<Instant>,
    render_gate: RwLock<()>,
    teardown_handle: Mutex<Option<tokio::task::JoinHandle<()>>>,
    resident: AtomicBool,
    requests_this_session: AtomicUsize,
    session_launches: AtomicU64,
    renders: AtomicU64,
    idle_teardowns: AtomicU64,
    session_cap_teardowns: AtomicU64,
    blocked_images: AtomicU64,
    blocked_media: AtomicU64,
    blocked_fonts: AtomicU64,
}

#[derive(Default)]
struct RestartState {
    ever_launched: bool,
    restarts: u32,
}

const MAX_RESTARTS: u32 = 1;
const BROWSER_CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

impl BrowserLifecycle {
    pub fn new(discovery: Option<BrowserDiscovery>, config: BrowserConfig) -> Self {
        Self {
            discovery,
            config,
            mode: BrowserExecutionMode::AnonymousEphemeral,
            browser: Mutex::new(None),
            handler_handle: Mutex::new(None),
            restart_state: Mutex::new(RestartState::default()),
            user_data_dir: Mutex::new(None),
            idle_timeout: Duration::from_millis(DEFAULT_IDLE_TIMEOUT_MS),
            last_activity: StdMutex::new(Instant::now()),
            render_gate: RwLock::new(()),
            teardown_handle: Mutex::new(None),
            resident: AtomicBool::new(false),
            requests_this_session: AtomicUsize::new(0),
            session_launches: AtomicU64::new(0),
            renders: AtomicU64::new(0),
            idle_teardowns: AtomicU64::new(0),
            session_cap_teardowns: AtomicU64::new(0),
            blocked_images: AtomicU64::new(0),
            blocked_media: AtomicU64::new(0),
            blocked_fonts: AtomicU64::new(0),
        }
    }

    pub fn for_persistent_profile(
        discovery: Option<BrowserDiscovery>,
        config: BrowserConfig,
        user_data_dir: PathBuf,
    ) -> Self {
        Self {
            discovery,
            config,
            mode: BrowserExecutionMode::PersistentProfile { user_data_dir },
            browser: Mutex::new(None),
            handler_handle: Mutex::new(None),
            restart_state: Mutex::new(RestartState::default()),
            user_data_dir: Mutex::new(None),
            idle_timeout: Duration::from_millis(DEFAULT_IDLE_TIMEOUT_MS),
            last_activity: StdMutex::new(Instant::now()),
            render_gate: RwLock::new(()),
            teardown_handle: Mutex::new(None),
            resident: AtomicBool::new(false),
            requests_this_session: AtomicUsize::new(0),
            session_launches: AtomicU64::new(0),
            renders: AtomicU64::new(0),
            idle_teardowns: AtomicU64::new(0),
            session_cap_teardowns: AtomicU64::new(0),
            blocked_images: AtomicU64::new(0),
            blocked_media: AtomicU64::new(0),
            blocked_fonts: AtomicU64::new(0),
        }
    }

    pub fn with_idle_timeout(mut self, idle_timeout: Duration) -> Self {
        self.idle_timeout = idle_timeout;
        self
    }

    pub fn status(&self) -> BrowserLifecycleStatus {
        BrowserLifecycleStatus {
            resident: self.resident.load(Ordering::Relaxed),
            session_launches: self.session_launches.load(Ordering::Relaxed),
            renders: self.renders.load(Ordering::Relaxed),
            idle_teardowns: self.idle_teardowns.load(Ordering::Relaxed),
            session_cap_teardowns: self.session_cap_teardowns.load(Ordering::Relaxed),
            blocked_subresources: BlockedResourceCounters {
                images: self.blocked_images.load(Ordering::Relaxed),
                media: self.blocked_media.load(Ordering::Relaxed),
                fonts: self.blocked_fonts.load(Ordering::Relaxed),
            },
        }
    }

    pub(super) fn record_blocked_resource(&self, class: ResourceClass) {
        match class {
            ResourceClass::Image => &self.blocked_images,
            ResourceClass::Media => &self.blocked_media,
            ResourceClass::Font => &self.blocked_fonts,
            ResourceClass::Other => return,
        }
        .fetch_add(1, Ordering::Relaxed);
    }

    fn record_session_launch(&self) {
        self.requests_this_session.store(0, Ordering::Relaxed);
        self.session_launches.fetch_add(1, Ordering::Relaxed);
        self.resident.store(true, Ordering::Relaxed);
        self.touch();
    }

    pub(super) fn record_session_request(&self) {
        self.requests_this_session.fetch_add(1, Ordering::Relaxed);
    }

    pub async fn begin_render(&self) -> tokio::sync::RwLockReadGuard<'_, ()> {
        let guard = self.render_gate.read().await;
        self.renders.fetch_add(1, Ordering::Relaxed);
        guard
    }

    pub async fn begin_render_guard(self: &Arc<Self>) -> RenderFinishGuard<'_> {
        let gate = self.begin_render().await;
        RenderFinishGuard {
            lifecycle: self,
            gate: Some(gate),
            armed: true,
        }
    }

    pub async fn finish_render(&self, guard: tokio::sync::RwLockReadGuard<'_, ()>) {
        drop(guard);
        self.finish_render_accounting().await;
    }

    pub async fn finish_render_accounting(&self) {
        self.touch();
        if self.requests_this_session.load(Ordering::Relaxed) >= self.config.max_requests {
            let _write = self.render_gate.write().await;
            self.close_inner(CloseReason::SessionCap).await;
        }
    }

    /// Identity presented to origins instead of the headless token.
    /// Uses the detected Chrome version; omits the flag if it cannot be parsed.
    fn browser_user_agent(version: &str) -> Option<String> {
        let major = super::profiles::parse_browser_major_version(version)?;
        let platform = if cfg!(target_os = "macos") {
            "Macintosh; Intel Mac OS X 10_15_7"
        } else if cfg!(target_os = "windows") {
            "Windows NT 10.0; Win64; x64"
        } else {
            "X11; Linux x86_64"
        };
        Some(format!(
            "Mozilla/5.0 ({platform}) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{major}.0.0.0 Safari/537.36"
        ))
    }

    fn touch(&self) {
        if let Ok(mut last) = self.last_activity.lock() {
            *last = Instant::now();
        }
    }

    pub async fn ensure_browser(
        self: &Arc<Self>,
    ) -> Result<Arc<chromiumoxide::Browser>, BrowserLaunchError> {
        {
            let browser = self.browser.lock().await;
            if let Some(b) = browser.as_ref() {
                return Ok(Arc::clone(b));
            }
        }

        let mut state = self.restart_state.lock().await;

        // Re-check under the lock: a concurrent cold start may have
        // finished launching while this task waited.
        {
            let browser = self.browser.lock().await;
            if let Some(b) = browser.as_ref() {
                return Ok(Arc::clone(b));
            }
        }

        if state.ever_launched {
            if state.restarts >= MAX_RESTARTS {
                return Err(BrowserLaunchError::RestartLimitReached);
            }
            state.restarts += 1;
        }
        state.ever_launched = true;

        self.launch().await
    }

    async fn launch(self: &Arc<Self>) -> Result<Arc<chromiumoxide::Browser>, BrowserLaunchError> {
        let disc = self
            .discovery
            .as_ref()
            .ok_or(BrowserLaunchError::NoBrowser)?;

        if matches!(&self.mode, BrowserExecutionMode::PersistentProfile { .. })
            && !disc.headed_capable
        {
            return Err(BrowserLaunchError::HeadedUnavailable(
                disc.path.display().to_string(),
            ));
        }

        let (user_data_dir, anonymous) = match &self.mode {
            BrowserExecutionMode::AnonymousEphemeral => (self.create_user_data_dir().await?, true),
            BrowserExecutionMode::PersistentProfile { user_data_dir } => {
                if !user_data_dir.is_dir() {
                    return Err(BrowserLaunchError::LaunchFailed(format!(
                        "persistent browser profile directory is unavailable: {}",
                        user_data_dir.display()
                    )));
                }
                (user_data_dir.clone(), false)
            }
        };

        let mut bc = chromiumoxide::BrowserConfig::builder()
            .no_sandbox()
            .disable_default_args();

        if anonymous {
            bc = bc.incognito();
        }

        bc = bc.chrome_executable(&disc.path);

        // Separate key/value args avoid chromiumoxide doubling the `--` prefix.
        if let Some(user_agent) = Self::browser_user_agent(&disc.version) {
            bc = bc.arg(("user-agent", user_agent.as_str()));
        }

        if disc.headed_capable {
            bc = bc.arg(("headless", "new"));
        }
        let js_flags = self
            .config
            .js_heap_mb
            .map(|mb| format!("--max-old-space-size={mb}"));
        if let Some(js_flags) = js_flags.as_deref() {
            bc = bc.arg(("js-flags", js_flags));
        }
        bc = bc.arg("disable-extensions");
        bc = bc.arg("disable-component-extensions-with-background-pages");
        bc = bc.arg("disable-default-apps");
        bc = bc.arg("disable-dev-shm-usage");
        bc = bc.arg("disable-gpu");
        bc = bc.arg("no-first-run");
        bc = bc.arg("no-default-browser-check");
        bc = bc.arg("disable-background-networking");
        bc = bc.arg("disable-background-timer-throttling");
        bc = bc.arg("disable-backgrounding-occluded-windows");
        bc = bc.arg("disable-renderer-backgrounding");
        bc = bc.arg("disable-hang-monitor");
        bc = bc.arg("disable-prompt-on-repost");
        bc = bc.arg("disable-sync");
        bc = bc.arg("metrics-recording-only");
        bc = bc.arg(("password-store", "basic"));
        bc = bc.arg("use-mock-keychain");
        bc = bc.arg(("disable-features", "TranslateUI"));
        bc = bc.arg("disable-ipc-flooding-protection");
        bc = bc.arg("disable-extensions-http-auth-schemes");

        if self.config.block_media {
            bc = bc.arg(("autoplay-policy", "user-gesture-required"));
        } else {
            bc = bc.arg(("autoplay-policy", "no-user-gesture-required"));
        }

        let user_data_dir_arg = user_data_dir.display().to_string();
        bc = bc.arg(("user-data-dir", user_data_dir_arg.as_str()));

        let startup_timeout = Duration::from_millis(self.config.startup_timeout_ms);

        let config = bc
            .launch_timeout(startup_timeout)
            .build()
            .map_err(BrowserLaunchError::ConfigError)?;

        let (browser, mut handler) = chromiumoxide::Browser::launch(config)
            .await
            .map_err(|e| BrowserLaunchError::LaunchFailed(e.to_string()))?;

        let ephemeral_dir = anonymous.then(|| user_data_dir.clone());
        let self_weak = Arc::downgrade(self);
        let handle = tokio::spawn(async move {
            use futures::StreamExt;
            while let Some(_event) = handler.next().await {}
            if let Some(lifecycle) = self_weak.upgrade() {
                {
                    let mut browser = lifecycle.browser.lock().await;
                    *browser = None;
                    lifecycle.resident.store(false, Ordering::Relaxed);
                }
                if let Some(dir) = ephemeral_dir {
                    lifecycle.release_ephemeral_dir(dir).await;
                }
            }
        });

        {
            let mut h = self.handler_handle.lock().await;
            *h = Some(handle);
        }
        let mut b = self.browser.lock().await;
        let browser = Arc::new(browser);
        self.record_session_launch();
        *b = Some(Arc::clone(&browser));
        drop(b);

        self.start_watchdog().await;

        Ok(browser)
    }

    async fn start_watchdog(self: &Arc<Self>) {
        let mut slot = self.teardown_handle.lock().await;
        if slot.as_ref().is_some_and(|handle| !handle.is_finished()) {
            return;
        }
        let weak = Arc::downgrade(self);
        let idle = self.idle_timeout;
        let tick = Duration::from_millis(
            u64::try_from(idle.as_millis() / 4)
                .unwrap_or(1)
                .clamp(10, 5_000),
        );
        *slot = Some(tokio::spawn(async move {
            loop {
                tokio::time::sleep(tick).await;
                let Some(lifecycle) = weak.upgrade() else {
                    return;
                };
                let write = lifecycle.render_gate.write().await;
                let idle_elapsed = lifecycle
                    .last_activity
                    .lock()
                    .map(|last| last.elapsed())
                    .unwrap_or_default();
                if lifecycle.resident.load(Ordering::Relaxed) && idle_elapsed >= idle {
                    lifecycle.close_inner(CloseReason::Idle).await;
                }
                drop(write);
            }
        }));
    }

    async fn stop_watchdog(&self) {
        let mut slot = self.teardown_handle.lock().await;
        if let Some(handle) = Option::take(&mut *slot) {
            handle.abort();
        }
    }

    async fn create_user_data_dir(&self) -> Result<PathBuf, BrowserLaunchError> {
        let dir = tokio::task::spawn_blocking(|| -> Result<PathBuf, BrowserLaunchError> {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let base = std::env::temp_dir().join("eggsearch-browser");
            std::fs::create_dir_all(&base).map_err(|e| {
                BrowserLaunchError::LaunchFailed(format!("failed to create browser temp dir: {e}"))
            })?;

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let perms = std::fs::Permissions::from_mode(0o700);
                std::fs::set_permissions(&base, perms).map_err(|e| {
                    BrowserLaunchError::LaunchFailed(format!(
                        "failed to set browser temp dir permissions: {e}"
                    ))
                })?;
            }

            let pid = std::process::id() as u64;
            for _ in 0..10 {
                let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
                let nanos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                let suffix = nanos ^ ((pid as u128) << 32) ^ (counter as u128);
                let dir = base.join(format!("ctx-{suffix}"));
                match std::fs::create_dir(&dir) {
                    Ok(()) => {
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            let perms = std::fs::Permissions::from_mode(0o700);
                            std::fs::set_permissions(&dir, perms).map_err(|e| {
                                BrowserLaunchError::LaunchFailed(format!(
                                    "failed to set browser context dir permissions: {e}"
                                ))
                            })?;
                        }
                        return Ok(dir);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => {
                        return Err(BrowserLaunchError::LaunchFailed(format!(
                            "failed to create browser context dir: {e}"
                        )))
                    }
                }
            }
            Err(BrowserLaunchError::LaunchFailed(
                "failed to create browser context dir after retries".into(),
            ))
        })
        .await
        .map_err(|e| {
            BrowserLaunchError::LaunchFailed(format!("browser temp dir task failed: {e}"))
        })??;

        {
            let mut ud = self.user_data_dir.lock().await;
            *ud = Some(dir.clone());
        }

        Ok(dir)
    }

    pub async fn close(&self) {
        let _write = self.render_gate.write().await;
        self.stop_watchdog().await;
        self.close_inner(CloseReason::Explicit).await;
    }

    async fn close_inner(&self, reason: CloseReason) {
        let taken = {
            let mut browser = self.browser.lock().await;
            browser.take()
        };
        if let Some(browser) = taken {
            if let Ok(mut inner) = Arc::try_unwrap(browser) {
                if tokio::time::timeout(BROWSER_CLOSE_TIMEOUT, inner.close())
                    .await
                    .is_err()
                {
                    tracing::warn!("browser close timed out; releasing the lifecycle anyway");
                }
            }
        }
        self.resident.store(false, Ordering::Relaxed);
        self.requests_this_session.store(0, Ordering::Relaxed);
        {
            let mut handle = self.handler_handle.lock().await;
            if let Some(h) = Option::take(&mut *handle) {
                h.abort();
            }
        }
        self.cleanup_user_data_dir().await;
        {
            // A planned teardown restores the cold-start launch budget; only failed launches consume it.
            let mut state = self.restart_state.lock().await;
            *state = RestartState::default();
        }
        match reason {
            CloseReason::Explicit => {}
            CloseReason::Idle => {
                self.idle_teardowns.fetch_add(1, Ordering::Relaxed);
            }
            CloseReason::SessionCap => {
                self.session_cap_teardowns.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    async fn cleanup_user_data_dir(&self) {
        if !matches!(&self.mode, BrowserExecutionMode::AnonymousEphemeral) {
            return;
        }
        let mut dir = self.user_data_dir.lock().await;
        if let Some(path) = dir.take() {
            let _ = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(&path)).await;
        }
    }

    /// Remove the ephemeral directory owned by a crashed launch without
    /// clearing a slot that a newer launch has already reclaimed.
    async fn release_ephemeral_dir(&self, dir: PathBuf) {
        if !matches!(&self.mode, BrowserExecutionMode::AnonymousEphemeral) {
            return;
        }
        {
            let mut slot = self.user_data_dir.lock().await;
            if slot.as_deref() == Some(dir.as_path()) {
                slot.take();
            }
        }
        let _ = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(&dir)).await;
    }

    pub fn is_available(&self) -> bool {
        self.discovery.is_some()
    }

    pub fn config(&self) -> BrowserConfig {
        self.config.clone()
    }

    pub fn is_persistent_profile(&self) -> bool {
        matches!(&self.mode, BrowserExecutionMode::PersistentProfile { .. })
    }

    pub fn discovery(&self) -> Option<&BrowserDiscovery> {
        self.discovery.as_ref()
    }
}

impl Drop for BrowserLifecycle {
    fn drop(&mut self) {
        match self.handler_handle.try_lock() {
            Ok(mut handle) => {
                if let Some(h) = handle.take() {
                    h.abort();
                }
            }
            Err(_) => {
                tracing::warn!("browser lifecycle drop: handler_handle mutex already locked");
            }
        }
        match self.teardown_handle.try_lock() {
            Ok(mut handle) => {
                if let Some(h) = handle.take() {
                    h.abort();
                }
            }
            Err(_) => {
                tracing::warn!("browser lifecycle drop: teardown_handle mutex already locked");
            }
        }
        if matches!(&self.mode, BrowserExecutionMode::AnonymousEphemeral) {
            match self.user_data_dir.try_lock() {
                Ok(mut dir) => {
                    if let Some(path) = dir.take() {
                        let _ = std::fs::remove_dir_all(&path);
                    }
                }
                Err(_) => {
                    tracing::warn!(
                        "browser lifecycle drop: user_data_dir mutex locked, leaking ephemeral dir"
                    );
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum BrowserLaunchError {
    NoBrowser,
    HeadedUnavailable(String),
    ConfigError(String),
    LaunchFailed(String),
    RestartLimitReached,
}

impl std::fmt::Display for BrowserLaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoBrowser => write!(f, "no browser executable discovered"),
            Self::HeadedUnavailable(path) => write!(
                f,
                "browser {path} cannot run headed; a persistent profile requires a headed-capable Chrome/Chromium"
            ),
            Self::ConfigError(e) => write!(f, "browser config error: {e}"),
            Self::LaunchFailed(e) => write!(f, "browser launch failed: {e}"),
            Self::RestartLimitReached => write!(f, "browser restart limit reached"),
        }
    }
}

impl std::error::Error for BrowserLaunchError {}

#[cfg(test)]
mod tests {
    use super::super::types::{BrowserDiscovery, BrowserFamily, BrowserSource};
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn browser_identity_names_the_detected_chrome_build() {
        let ua = BrowserLifecycle::browser_user_agent("Google Chrome 157.0.8103.40")
            .expect("a detected version parses");
        assert!(ua.contains("Chrome/157.0.0.0"), "{ua}");
        assert!(!ua.contains("Headless"), "{ua}");
        assert!(ua.starts_with("Mozilla/5.0 ("), "{ua}");
        assert!(BrowserLifecycle::browser_user_agent("unknown").is_none());
    }

    #[tokio::test]
    async fn persistent_profile_refuses_a_headless_only_executable() {
        let profile_dir = TempDir::new().expect("temp dir");
        let discovery = BrowserDiscovery {
            path: PathBuf::from("/synthetic/chrome-headless-shell"),
            family: BrowserFamily::HeadlessShell,
            version: "Google Chrome for Testing 158.0.0.0".to_string(),
            source: BrowserSource::AutoDiscovered,
            headed_capable: false,
        };
        let lifecycle = Arc::new(BrowserLifecycle::for_persistent_profile(
            Some(discovery),
            BrowserConfig::default(),
            profile_dir.path().to_path_buf(),
        ));
        assert!(matches!(
            lifecycle.ensure_browser().await,
            Err(BrowserLaunchError::HeadedUnavailable(path)) if path.ends_with("chrome-headless-shell")
        ));
    }

    #[tokio::test]
    async fn persistent_profile_close_does_not_remove_profile_directory(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let profile_dir = TempDir::new()?;
        let path = profile_dir.path().to_path_buf();
        let lifecycle =
            BrowserLifecycle::for_persistent_profile(None, BrowserConfig::default(), path.clone());

        assert!(lifecycle.is_persistent_profile());
        lifecycle.close().await;
        assert!(path.exists());
        Ok(())
    }

    #[tokio::test]
    async fn anonymous_close_removes_ephemeral_directory() {
        let lifecycle = BrowserLifecycle::new(None, BrowserConfig::default());
        let path = lifecycle
            .create_user_data_dir()
            .await
            .expect("temp directory");

        assert!(!lifecycle.is_persistent_profile());
        assert!(path.exists());
        lifecycle.close().await;
        assert!(!path.exists());
    }

    #[tokio::test]
    async fn crash_handler_cleanup_removes_the_crashed_launch_directory() {
        let lifecycle = BrowserLifecycle::new(None, BrowserConfig::default());
        let path = lifecycle
            .create_user_data_dir()
            .await
            .expect("temp directory");
        assert!(path.exists());

        lifecycle.release_ephemeral_dir(path.clone()).await;

        assert!(!path.exists(), "crashed launch directory must be removed");
        assert!(
            lifecycle.user_data_dir.lock().await.is_none(),
            "slot clears when it still points at the crashed launch"
        );
    }

    #[tokio::test]
    async fn crash_handler_cleanup_keeps_a_newer_launch_directory() {
        let lifecycle = BrowserLifecycle::new(None, BrowserConfig::default());
        let old = lifecycle
            .create_user_data_dir()
            .await
            .expect("old temp directory");
        let new = lifecycle
            .create_user_data_dir()
            .await
            .expect("new temp directory");
        assert_ne!(old, new);

        lifecycle.release_ephemeral_dir(old.clone()).await;

        assert!(!old.exists(), "crashed launch directory must be removed");
        assert!(new.exists(), "newer launch directory must survive");
        assert_eq!(
            lifecycle.user_data_dir.lock().await.as_deref(),
            Some(new.as_path()),
            "slot must keep the newer launch directory"
        );
        lifecycle.release_ephemeral_dir(new).await;
    }

    #[tokio::test]
    async fn concurrent_cold_starts_do_not_fail_with_restart_limit() {
        let lifecycle = Arc::new(BrowserLifecycle::new(None, BrowserConfig::default()));
        let (a, b) = tokio::join!(lifecycle.ensure_browser(), lifecycle.ensure_browser());
        assert!(matches!(a, Err(BrowserLaunchError::NoBrowser)));
        assert!(matches!(b, Err(BrowserLaunchError::NoBrowser)));
    }

    #[tokio::test]
    async fn restart_budget_allows_one_retry_then_limits() {
        let lifecycle = Arc::new(BrowserLifecycle::new(None, BrowserConfig::default()));
        assert!(matches!(
            lifecycle.ensure_browser().await,
            Err(BrowserLaunchError::NoBrowser)
        ));
        assert!(matches!(
            lifecycle.ensure_browser().await,
            Err(BrowserLaunchError::NoBrowser)
        ));
        assert!(matches!(
            lifecycle.ensure_browser().await,
            Err(BrowserLaunchError::RestartLimitReached)
        ));
    }

    #[tokio::test]
    async fn planned_teardown_restores_the_launch_budget() {
        for reason in [
            CloseReason::Idle,
            CloseReason::SessionCap,
            CloseReason::Explicit,
        ] {
            let lifecycle = Arc::new(BrowserLifecycle::new(None, BrowserConfig::default()));
            {
                let mut state = lifecycle.restart_state.lock().await;
                state.ever_launched = true;
                state.restarts = MAX_RESTARTS;
            }
            lifecycle.close_inner(reason).await;
            assert!(
                matches!(
                    lifecycle.ensure_browser().await,
                    Err(BrowserLaunchError::NoBrowser)
                ),
                "a planned {reason:?} teardown must allow the next launch attempt"
            );
        }
    }

    #[tokio::test]
    async fn status_starts_zeroed_and_explicit_close_does_not_count_as_teardown() {
        let lifecycle = BrowserLifecycle::new(None, BrowserConfig::default());
        assert_eq!(lifecycle.status(), BrowserLifecycleStatus::default());
        lifecycle.close().await;
        let status = lifecycle.status();
        assert!(!status.resident);
        assert_eq!(status.idle_teardowns, 0);
        assert_eq!(status.session_cap_teardowns, 0);
    }

    #[tokio::test]
    async fn teardown_gate_waits_for_an_in_flight_render() {
        let lifecycle = Arc::new(BrowserLifecycle::new(None, BrowserConfig::default()));
        let render = lifecycle.begin_render().await;
        let waiter = {
            let lifecycle = Arc::clone(&lifecycle);
            tokio::spawn(async move {
                let _write = lifecycle.render_gate.write().await;
                true
            })
        };
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(
            !waiter.is_finished(),
            "teardown must wait for the in-flight render"
        );
        drop(render);
        assert!(waiter.await.expect("waiter task"));
    }

    #[tokio::test]
    async fn idle_watchdog_closes_a_resident_session() {
        let lifecycle = Arc::new(
            BrowserLifecycle::new(None, BrowserConfig::default())
                .with_idle_timeout(Duration::from_millis(40)),
        );
        lifecycle.resident.store(true, Ordering::Relaxed);
        if let Ok(mut last) = lifecycle.last_activity.lock() {
            *last = Instant::now() - Duration::from_secs(1);
        }
        lifecycle.start_watchdog().await;
        tokio::time::sleep(Duration::from_millis(200)).await;
        let status = lifecycle.status();
        assert!(!status.resident, "watchdog must close the session");
        assert_eq!(status.idle_teardowns, 1);
        lifecycle.close().await;
    }

    #[tokio::test]
    async fn idle_watchdog_leaves_recent_activity_alone() {
        let lifecycle = Arc::new(
            BrowserLifecycle::new(None, BrowserConfig::default())
                .with_idle_timeout(Duration::from_millis(400)),
        );
        lifecycle.resident.store(true, Ordering::Relaxed);
        lifecycle.start_watchdog().await;
        tokio::time::sleep(Duration::from_millis(150)).await;
        assert!(lifecycle.status().resident);
        assert_eq!(lifecycle.status().idle_teardowns, 0);
        lifecycle.close().await;
    }

    #[tokio::test]
    async fn cold_start_render_counts_toward_session_cap() {
        let config = BrowserConfig {
            max_requests: 1,
            ..BrowserConfig::default()
        };
        let lifecycle = BrowserLifecycle::new(None, config);
        let gate = lifecycle.begin_render().await;
        assert_eq!(lifecycle.requests_this_session.load(Ordering::Relaxed), 0);
        lifecycle.record_session_launch();
        assert_eq!(lifecycle.requests_this_session.load(Ordering::Relaxed), 0);
        lifecycle.record_session_request();
        assert_eq!(lifecycle.requests_this_session.load(Ordering::Relaxed), 1);
        lifecycle.finish_render(gate).await;
        let status = lifecycle.status();
        assert_eq!(status.renders, 1);
        assert_eq!(status.session_launches, 1);
        assert_eq!(status.session_cap_teardowns, 1);
        assert!(!status.resident);
    }

    #[tokio::test]
    async fn session_cap_counts_only_acquired_browser_requests_once() {
        let config = BrowserConfig {
            max_requests: 3,
            ..BrowserConfig::default()
        };
        let lifecycle = BrowserLifecycle::new(None, config);

        let first = lifecycle.begin_render().await;
        assert_eq!(lifecycle.requests_this_session.load(Ordering::Relaxed), 0);
        lifecycle.record_session_launch();
        lifecycle.record_session_request();
        lifecycle.finish_render(first).await;
        assert_eq!(lifecycle.requests_this_session.load(Ordering::Relaxed), 1);
        assert_eq!(lifecycle.status().session_cap_teardowns, 0);

        let second = lifecycle.begin_render().await;
        assert_eq!(lifecycle.requests_this_session.load(Ordering::Relaxed), 1);
        lifecycle.record_session_request();
        lifecycle.finish_render(second).await;
        assert_eq!(lifecycle.requests_this_session.load(Ordering::Relaxed), 2);
        assert_eq!(lifecycle.status().session_cap_teardowns, 0);

        let third = lifecycle.begin_render().await;
        lifecycle.record_session_request();
        lifecycle.finish_render(third).await;
        let status = lifecycle.status();
        assert_eq!(status.renders, 3);
        assert_eq!(status.session_cap_teardowns, 1);
        assert!(!status.resident);
    }

    #[tokio::test]
    async fn failed_browser_launch_does_not_consume_session_cap() {
        let config = BrowserConfig {
            max_requests: 1,
            ..BrowserConfig::default()
        };
        let lifecycle = Arc::new(BrowserLifecycle::new(None, config));
        let gate = lifecycle.begin_render().await;
        assert!(matches!(
            lifecycle.ensure_browser().await,
            Err(BrowserLaunchError::NoBrowser)
        ));
        lifecycle.finish_render(gate).await;
        let status = lifecycle.status();
        assert_eq!(status.renders, 1);
        assert_eq!(status.session_cap_teardowns, 0);
        assert!(!status.resident);
    }

    #[tokio::test]
    async fn teardown_is_idempotent() {
        let lifecycle = BrowserLifecycle::new(None, BrowserConfig::default());
        lifecycle.close().await;
        lifecycle.close().await;
        assert_eq!(lifecycle.status().idle_teardowns, 0);
    }

    #[tokio::test]
    async fn dropped_render_guard_finishes_accounting() {
        let config = BrowserConfig {
            max_requests: 1,
            ..BrowserConfig::default()
        };
        let lifecycle = Arc::new(BrowserLifecycle::new(None, config));
        lifecycle.resident.store(true, Ordering::Relaxed);
        let (started_tx, started_rx) = tokio::sync::oneshot::channel();
        let task = {
            let lifecycle = Arc::clone(&lifecycle);
            tokio::spawn(async move {
                let guard = lifecycle.begin_render_guard().await;
                lifecycle.record_session_request();
                let _ = started_tx.send(());
                std::future::pending::<()>().await;
                drop(guard);
            })
        };

        started_rx.await.expect("render started");
        task.abort();
        let _ = task.await;
        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                if lifecycle.status().session_cap_teardowns == 1 {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("cancelled render finishes accounting");

        let status = lifecycle.status();
        assert_eq!(status.renders, 1);
        assert_eq!(status.session_cap_teardowns, 1);
        assert!(!status.resident);
    }
}
