//! Cache-first loading with a stale fallback, so the app works offline.
use std::future::Future;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use super::cache::Cache;
use super::error::DataError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Network,
    Cache,
    /// Expired cache served because the refresh failed.
    Stale,
}

#[derive(Debug)]
pub struct Loaded<T> {
    pub data: T,
    pub source: Source,
    pub fetched_at: u64,
    /// Why fresh data is missing, or why it could not be saved.
    pub warning: Option<&'static str>,
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub async fn load<T, F, Fut>(
    cache: &Cache,
    key: &str,
    ttl: Duration,
    force: bool,
    fetch: F,
    parse: fn(&str) -> Result<T, DataError>,
) -> Result<Loaded<T>, DataError>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<String, DataError>>,
{
    let now = now();
    // A broken or unreadable cache entry is treated as missing.
    let cached = cache.get(key).ok().flatten().and_then(|entry| {
        let text = std::str::from_utf8(&entry.body).ok()?;
        Some((parse(text).ok()?, entry.fetched_at))
    });

    let cached = match cached {
        Some((data, fetched_at)) if !force => {
            // A timestamp from the future (clock was wrong) counts as expired.
            let fresh = now
                .checked_sub(fetched_at)
                .is_some_and(|age| age < ttl.as_secs());
            let failure = cache.recent_failure(key);
            if fresh || failure.is_some() {
                return Ok(Loaded {
                    data,
                    source: if fresh { Source::Cache } else { Source::Stale },
                    fetched_at,
                    warning: if fresh { None } else { failure },
                });
            }
            Some((data, fetched_at))
        }
        // Without a copy to serve, a recent failure is repeated instead of the request.
        None if !force => match cache.recent_failure(key) {
            Some("rate_limit") => return Err(DataError::RateLimit),
            Some(_) => return Err(DataError::Network("recent request failed".into())),
            None => None,
        },
        other => other,
    };

    let fresh = match fetch().await {
        Ok(body) => parse(&body).map(|data| (data, body)),
        Err(e) => Err(e),
    };

    cache.set_failure(key, fresh.as_ref().err().map(DataError::kind));

    match (fresh, cached) {
        (Ok((data, body)), _) => Ok(Loaded {
            data,
            source: Source::Network,
            fetched_at: now,
            warning: cache.put(key, body.as_bytes(), now).err().map(|e| e.kind()),
        }),
        (Err(e), Some((data, fetched_at))) => Ok(Loaded {
            data,
            source: Source::Stale,
            fetched_at,
            warning: Some(e.kind()),
        }),
        (Err(e), None) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: Duration = Duration::from_secs(3600);

    fn number(s: &str) -> Result<u32, DataError> {
        s.parse().map_err(|_| DataError::BadData(s.into()))
    }

    async fn run(
        cache: &Cache,
        force: bool,
        reply: Result<&str, DataError>,
    ) -> Result<Loaded<u32>, DataError> {
        let reply = reply.map(str::to_string);
        load(cache, "k", HOUR, force, || async { reply }, number).await
    }

    fn offline() -> Result<&'static str, DataError> {
        Err(DataError::Network("offline".into()))
    }

    fn cache_with(body: &str, age: u64) -> Cache {
        let cache = Cache::in_memory().expect("cache");
        cache.put("k", body.as_bytes(), now() - age).expect("put");
        cache
    }

    #[tokio::test]
    async fn fresh_cache_skips_network() {
        let got = run(&cache_with("1", 10), false, offline())
            .await
            .expect("load");
        assert_eq!(
            (got.data, got.source, got.warning),
            (1, Source::Cache, None)
        );
    }

    #[tokio::test]
    async fn expired_or_forced_fetches() {
        for (age, force) in [(7200, false), (10, true)] {
            let cache = cache_with("1", age);
            let got = run(&cache, force, Ok("2")).await.expect("load");
            assert_eq!((got.data, got.source), (2, Source::Network));
            assert_eq!(cache.get("k").expect("get").expect("entry").body, b"2");
        }
    }

    #[tokio::test]
    async fn failure_falls_back_to_stale_and_keeps_cache() {
        for reply in [offline(), Ok("garbage")] {
            let cache = cache_with("1", 7200);
            let got = run(&cache, false, reply).await.expect("load");
            assert_eq!((got.data, got.source), (1, Source::Stale));
            assert!(got.warning.is_some());
            assert_eq!(cache.get("k").expect("get").expect("entry").body, b"1");
        }
    }

    #[tokio::test]
    async fn recent_failure_is_not_retried_unless_forced() {
        let cache = cache_with("1", 7200);
        run(&cache, false, offline()).await.expect("load");
        let got = run(&cache, false, Ok("2")).await.expect("load");
        assert_eq!(
            (got.data, got.source, got.warning),
            (1, Source::Stale, Some("network"))
        );
        let got = run(&cache, true, Ok("2")).await.expect("load");
        assert_eq!((got.data, got.source), (2, Source::Network));
    }

    #[tokio::test]
    async fn future_timestamp_is_refreshed() {
        let cache = Cache::in_memory().expect("cache");
        cache.put("k", b"1", now() + 100_000).expect("put");
        let got = run(&cache, false, Ok("2")).await.expect("load");
        assert_eq!(got.source, Source::Network);
    }

    #[tokio::test]
    async fn failure_without_cache_is_not_retried_at_once() {
        let cache = Cache::in_memory().expect("cache");
        assert!(run(&cache, false, offline()).await.is_err());
        assert!(run(&cache, false, Ok("2")).await.is_err());
        assert!(run(&cache, true, Ok("2")).await.is_ok());
    }

    #[tokio::test]
    async fn failure_without_cache_is_an_error() {
        let cache = Cache::in_memory().expect("cache");
        assert!(run(&cache, false, offline()).await.is_err());
    }
}
