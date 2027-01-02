//! Bounded process-local cache of raw search fan-outs; incomplete fan-outs are never stored.
//! Coalesced calls share the leader's dispatch window and retry after leader failure. See `architecture/meta.md`.

use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use lru::LruCache;
use tokio::sync::broadcast;

use crate::core::identity::{write_str, write_usize, FnvHasher};
use crate::core::query::{Freshness, SafeSearch, SearchDateRange, SearchIntent, WebSearchRequest};
use crate::meta::engines::error::EngineError;
use crate::meta::engines::models::SearchResult;

/// Domain-separated, versioned namespace for search-cache keys.
const SEARCH_CACHE_KEY_PREFIX: &[u8] = b"eggsearch-search-cache-v1\0";

/// Bump to invalidate stored entries without changing the hash algorithm.
const CACHE_SCHEMA_VERSION: u32 = 1;

/// Per-entry row cap; oversized fan-outs bypass storage.
pub(crate) const MAX_CACHED_ROWS_PER_ENTRY: usize = 1024;

/// Bound failed coalesced waits before the caller runs its own fan-out.
const MAX_COALESCED_FALLBACKS: u32 = 2;

const DEFAULT_TTL: Duration = Duration::from_secs(300);
const DEFAULT_MAX_ENTRIES: usize = 128;

type CachedLists = Vec<(String, Vec<SearchResult>)>;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Settings for the process-local search-result cache.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SearchCacheSettings {
    /// Time-to-live for a stored entry. A zero TTL disables the cache.
    pub ttl: Duration,
    /// Maximum number of stored entries. Values below one are clamped to one.
    pub max_entries: usize,
}

impl SearchCacheSettings {
    /// Whether these settings enable the cache.
    pub fn is_enabled(&self) -> bool {
        !self.ttl.is_zero()
    }
}

impl Default for SearchCacheSettings {
    fn default() -> Self {
        Self {
            ttl: DEFAULT_TTL,
            max_entries: DEFAULT_MAX_ENTRIES,
        }
    }
}

/// Canonical key over inputs affecting raw provider lists; query whitespace and unordered lists normalize.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SearchCacheKey {
    pub(crate) query: String,
    pub(crate) providers: Vec<String>,
    pub(crate) intent: Option<SearchIntent>,
    pub(crate) freshness: Freshness,
    pub(crate) date_range: Option<SearchDateRange>,
    pub(crate) include_domains: Vec<String>,
    pub(crate) exclude_domains: Vec<String>,
    pub(crate) language: Option<String>,
    pub(crate) region: Option<String>,
    pub(crate) safe_search: Option<SafeSearch>,
    pub(crate) effective_max_results: usize,
    pub(crate) candidate_limit: usize,
    pub(crate) excerpt_count: usize,
}

impl SearchCacheKey {
    /// Build a canonical key from the request, the caller's intent (or
    /// `None` when the caller omitted it), and the resolved provider list.
    pub(crate) fn from_request(
        req: &WebSearchRequest,
        caller_intent: Option<SearchIntent>,
        queried_ids: &[String],
        effective_max_results: usize,
        candidate_limit: usize,
    ) -> Self {
        Self {
            query: normalize_query(&req.query),
            providers: sorted_unique(queried_ids),
            intent: caller_intent,
            freshness: req.freshness,
            date_range: req.date_range.clone(),
            include_domains: sorted_unique(&req.include_domains),
            exclude_domains: sorted_unique(&req.exclude_domains),
            language: req.language.clone(),
            region: req.region.clone(),
            safe_search: req.safe_search,
            effective_max_results,
            candidate_limit,
            excerpt_count: req.effective_excerpt_count(),
        }
    }

    /// Stable FNV-1a digest over every key field.
    pub(crate) fn digest(&self) -> u64 {
        let mut hasher = FnvHasher::new();
        hasher.write(SEARCH_CACHE_KEY_PREFIX);
        hasher.write(&CACHE_SCHEMA_VERSION.to_le_bytes());
        write_str(&mut hasher, &self.query);
        write_list(&mut hasher, &self.providers);
        match self.intent {
            None => write_tag(&mut hasher, 0),
            Some(intent) => {
                write_tag(&mut hasher, 1);
                write_str(&mut hasher, intent.as_str());
            }
        }
        write_str(&mut hasher, self.freshness.as_str());
        match &self.date_range {
            None => write_tag(&mut hasher, 0),
            Some(range) => {
                write_tag(&mut hasher, 1);
                write_str(&mut hasher, &range.start);
                write_str(&mut hasher, &range.end);
            }
        }
        write_list(&mut hasher, &self.include_domains);
        write_list(&mut hasher, &self.exclude_domains);
        write_optional_str(&mut hasher, self.language.as_deref());
        write_optional_str(&mut hasher, self.region.as_deref());
        match self.safe_search {
            None => write_tag(&mut hasher, 0),
            Some(safe_search) => {
                write_tag(&mut hasher, 1);
                write_str(&mut hasher, safe_search.as_str());
            }
        }
        write_usize(&mut hasher, self.effective_max_results);
        write_usize(&mut hasher, self.candidate_limit);
        write_usize(&mut hasher, self.excerpt_count);
        hasher.finish()
    }
}

fn normalize_query(query: &str) -> String {
    query.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn sorted_unique(values: &[String]) -> Vec<String> {
    let mut values = values.to_vec();
    values.sort();
    values.dedup();
    values
}

fn write_tag(hasher: &mut FnvHasher, tag: u8) {
    hasher.write(&[tag]);
}

fn write_optional_str(hasher: &mut FnvHasher, value: Option<&str>) {
    match value {
        None => write_tag(hasher, 0),
        Some(value) => {
            write_tag(hasher, 1);
            write_str(hasher, value);
        }
    }
}

fn write_list(hasher: &mut FnvHasher, values: &[String]) {
    write_usize(hasher, values.len());
    for value in values {
        write_str(hasher, value);
    }
}

#[derive(Debug)]
pub(crate) struct SearchFanout {
    pub(crate) lists: CachedLists,
    pub(crate) failures: Vec<(String, EngineError)>,
    pub(crate) result_latencies_ms: Vec<u64>,
    pub(crate) failure_latencies_ms: Vec<u64>,
    pub(crate) deadline_interrupted: bool,
}

impl SearchFanout {
    /// Partial or deadline-interrupted fan-outs cannot be reused from cache.
    pub(crate) fn is_cacheable(&self) -> bool {
        self.failures.is_empty() && !self.deadline_interrupted
    }

    fn row_count(&self) -> usize {
        self.lists.iter().map(|(_, results)| results.len()).sum()
    }

    fn from_cached(lists: Arc<CachedLists>) -> Self {
        Self {
            lists: (*lists).clone(),
            failures: Vec::new(),
            result_latencies_ms: Vec::new(),
            failure_latencies_ms: Vec::new(),
            deadline_interrupted: false,
        }
    }
}

/// How a call obtained its raw fan-out.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CacheDisposition {
    /// Served from a stored entry.
    Hit,
    /// Served from another call's in-flight fan-out.
    Coalesced,
    /// This call executed its own fan-out.
    Miss,
    /// The cache is disabled; this call executed its own fan-out.
    Disabled,
}

impl CacheDisposition {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Hit => "hit",
            Self::Coalesced => "coalesced",
            Self::Miss => "miss",
            Self::Disabled => "disabled",
        }
    }

    /// Whether this call ran a fan-out and may record provider health.
    pub(crate) fn conducted_fanout(self) -> bool {
        matches!(self, Self::Miss | Self::Disabled)
    }
}

/// A resolved fan-out plus how it was obtained.
pub(crate) struct ResolvedSearch {
    pub(crate) fanout: SearchFanout,
    pub(crate) disposition: CacheDisposition,
}

impl ResolvedSearch {
    pub(crate) fn into_parts(self) -> (SearchFanout, CacheDisposition) {
        (self.fanout, self.disposition)
    }
}

/// Cache counters; misses include coalesced calls, bypasses are incomplete/oversized fan-outs, and evictions are capacity-only.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct SearchCacheStats {
    pub(crate) entries: usize,
    pub(crate) hits: u64,
    pub(crate) misses: u64,
    pub(crate) coalesced: u64,
    pub(crate) bypassed: u64,
    pub(crate) evictions: u64,
}

#[derive(Debug, Default)]
struct SearchCacheCounters {
    hits: AtomicU64,
    misses: AtomicU64,
    coalesced: AtomicU64,
    bypassed: AtomicU64,
    evictions: AtomicU64,
}

#[derive(Debug)]
struct CachedSearchEntry {
    key: SearchCacheKey,
    lists: Arc<CachedLists>,
    stored_at: Instant,
}

enum InflightSlot<'a> {
    Lead(InflightGuard<'a>),
    Follow(broadcast::Receiver<Arc<CachedLists>>),
}

/// Removes the in-flight entry on every exit path so cancelled or panicking leaders cannot strand waiters.
struct InflightGuard<'a> {
    cache: &'a SearchCache,
    digest: u64,
    armed: bool,
}

impl InflightGuard<'_> {
    fn finish(mut self, lists: Option<Arc<CachedLists>>) {
        self.armed = false;
        self.cache.release(self.digest, lists);
    }
}

impl Drop for InflightGuard<'_> {
    fn drop(&mut self) {
        if self.armed {
            self.cache.release(self.digest, None);
        }
    }
}

/// Bounded LRU store plus single-flight coalescer for `web_search` fan-outs.
pub(crate) struct SearchCache {
    settings: SearchCacheSettings,
    entries: Mutex<LruCache<u64, CachedSearchEntry>>,
    inflight: Mutex<HashMap<u64, broadcast::Sender<Arc<CachedLists>>>>,
    counters: SearchCacheCounters,
}

impl SearchCache {
    pub(crate) fn new(settings: SearchCacheSettings) -> Self {
        let capacity = std::num::NonZeroUsize::new(settings.max_entries.max(1))
            .unwrap_or(std::num::NonZeroUsize::MIN);
        Self {
            settings,
            entries: Mutex::new(LruCache::new(capacity)),
            inflight: Mutex::new(HashMap::new()),
            counters: SearchCacheCounters::default(),
        }
    }

    pub(crate) fn stats(&self) -> SearchCacheStats {
        SearchCacheStats {
            entries: lock(&self.entries).len(),
            hits: self.counters.hits.load(Ordering::Relaxed),
            misses: self.counters.misses.load(Ordering::Relaxed),
            coalesced: self.counters.coalesced.load(Ordering::Relaxed),
            bypassed: self.counters.bypassed.load(Ordering::Relaxed),
            evictions: self.counters.evictions.load(Ordering::Relaxed),
        }
    }

    /// Serve from cache, coalesce behind a leader, or run a fan-out; waiters retry if the leader fails or is incomplete.
    pub(crate) async fn resolve<F, Fut>(&self, key: SearchCacheKey, run: F) -> ResolvedSearch
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = SearchFanout>,
    {
        let digest = key.digest();
        if let Some(lists) = self.lookup(digest, &key) {
            self.counters.hits.fetch_add(1, Ordering::Relaxed);
            return ResolvedSearch {
                fanout: SearchFanout::from_cached(lists),
                disposition: CacheDisposition::Hit,
            };
        }
        self.counters.misses.fetch_add(1, Ordering::Relaxed);

        let mut slot = self.reserve(digest);
        let mut fallbacks = 0u32;
        loop {
            match slot {
                InflightSlot::Lead(guard) => return self.lead(key, digest, guard, run).await,
                InflightSlot::Follow(mut receiver) => {
                    if let Ok(lists) = receiver.recv().await {
                        self.counters.coalesced.fetch_add(1, Ordering::Relaxed);
                        return ResolvedSearch {
                            fanout: SearchFanout::from_cached(lists),
                            disposition: CacheDisposition::Coalesced,
                        };
                    }
                    fallbacks += 1;
                    if fallbacks >= MAX_COALESCED_FALLBACKS {
                        self.counters.bypassed.fetch_add(1, Ordering::Relaxed);
                        return ResolvedSearch {
                            fanout: run().await,
                            disposition: CacheDisposition::Miss,
                        };
                    }
                    slot = self.reserve(digest);
                }
            }
        }
    }

    async fn lead<F, Fut>(
        &self,
        key: SearchCacheKey,
        digest: u64,
        guard: InflightGuard<'_>,
        run: F,
    ) -> ResolvedSearch
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = SearchFanout>,
    {
        let fanout = run().await;
        let shareable = fanout.is_cacheable() && fanout.row_count() <= MAX_CACHED_ROWS_PER_ENTRY;
        let shared = shareable.then(|| Arc::new(fanout.lists.clone()));
        match shared.as_ref() {
            Some(lists) => self.store(key, digest, Arc::clone(lists)),
            None => {
                self.counters.bypassed.fetch_add(1, Ordering::Relaxed);
            }
        }
        guard.finish(shared);
        ResolvedSearch {
            fanout,
            disposition: CacheDisposition::Miss,
        }
    }

    fn lookup(&self, digest: u64, key: &SearchCacheKey) -> Option<Arc<CachedLists>> {
        let mut entries = lock(&self.entries);
        if let Some(entry) = entries.get(&digest) {
            if entry.stored_at.elapsed() < self.settings.ttl && entry.key == *key {
                return Some(Arc::clone(&entry.lists));
            }
        }
        entries.pop(&digest);
        None
    }

    fn store(&self, key: SearchCacheKey, digest: u64, lists: Arc<CachedLists>) {
        let entry = CachedSearchEntry {
            key,
            lists,
            stored_at: Instant::now(),
        };
        let mut entries = lock(&self.entries);
        if entries.push(digest, entry).is_some() {
            self.counters.evictions.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn reserve(&self, digest: u64) -> InflightSlot<'_> {
        let mut inflight = lock(&self.inflight);
        if let Some(sender) = inflight.get(&digest) {
            return InflightSlot::Follow(sender.subscribe());
        }
        let (sender, _) = broadcast::channel(1);
        inflight.insert(digest, sender);
        InflightSlot::Lead(InflightGuard {
            cache: self,
            digest,
            armed: true,
        })
    }

    fn release(&self, digest: u64, lists: Option<Arc<CachedLists>>) {
        let sender = lock(&self.inflight).remove(&digest);
        if let (Some(sender), Some(lists)) = (sender, lists) {
            let _ = sender.send(lists);
        }
    }

    #[cfg(test)]
    fn inflight_entries(&self) -> usize {
        lock(&self.inflight).len()
    }

    #[cfg(test)]
    fn inflight_waiters(&self, digest: u64) -> usize {
        lock(&self.inflight)
            .get(&digest)
            .map_or(0, |sender| sender.receiver_count())
    }
}

#[cfg(test)]
mod tests;
