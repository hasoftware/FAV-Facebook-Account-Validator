use anyhow::Result;
use reqwest::Client;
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
