use anyhow::Result;
use reqwest::Client;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

/// Build a reqwest HTTP client with optional proxy support.
/// Maps to C# `HttpFactory.NewClient`.
pub fn build_client(proxy_url: Option<&str>, timeout_secs: u64) -> Result<Client> {
    let mut builder = Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .connect_timeout(Duration::from_secs(timeout_secs))
        .cookie_store(true)
        .danger_accept_invalid_certs(false)
        .redirect(reqwest::redirect::Policy::limited(10));

    if let Some(url) = proxy_url {
        let proxy = reqwest::Proxy::all(url)?;
        builder = builder.proxy(proxy);
    }

    Ok(builder.build()?)
}

/// Upper bound on the number of distinct proxy clients kept alive at once.
/// Rotating-session residential proxies produce a unique URL per request, so
/// without a cap the cache would grow unbounded. When exceeded we drop the whole
/// cache (those sessions are single-use anyway and gain nothing from reuse).
const MAX_CACHED_PROXY_CLIENTS: usize = 512;

/// A pool of reqwest clients reused across requests.
///
/// Rebuilding a `Client` on every account check re-creates the entire TLS
/// config, DNS resolver and connection pool — a major CPU cost at high thread
/// counts — and forces a fresh TLS handshake each time. Cloning a `Client` is
/// cheap (it is internally reference-counted) and shares the underlying
/// connection pool, enabling keep-alive reuse. This keeps throughput identical
/// while cutting the per-request CPU dramatically.
pub struct HttpClientPool {
    timeout_secs: u64,
    /// Shared client used when no proxy is configured.
    no_proxy: Client,
    /// Clients keyed by proxy URL, so repeated (static) proxies reuse connections.
    proxied: Mutex<HashMap<String, Client>>,
}

impl HttpClientPool {
    /// Build a pool with the shared no-proxy client pre-created.
    pub fn new(timeout_secs: u64) -> Result<Self> {
        Ok(Self {
            timeout_secs,
            no_proxy: build_client(None, timeout_secs)?,
            proxied: Mutex::new(HashMap::new()),
        })
    }

    /// Get a client for the given proxy (or the shared no-proxy client).
    /// Returns a cheap clone that shares the underlying connection pool.
    pub fn get(&self, proxy_url: Option<&str>) -> Result<Client> {
        let url = match proxy_url {
            None => return Ok(self.no_proxy.clone()),
            Some(u) => u,
        };

        // Fast path: already have a client for this proxy.
        {
            let map = self.proxied.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(client) = map.get(url) {
                return Ok(client.clone());
            }
        }

        // Slow path: build once, then cache for reuse.
        let client = build_client(Some(url), self.timeout_secs)?;
        let mut map = self.proxied.lock().unwrap_or_else(|e| e.into_inner());
        if map.len() >= MAX_CACHED_PROXY_CLIENTS {
            map.clear();
        }
        map.insert(url.to_string(), client.clone());
        Ok(client)
    }
}
