use anyhow::Result;
use std::sync::Arc;

use crate::http::HttpClientPool;
use crate::models::{FbApiCallStatusCode, FbApiQueryResult};
use super::traits::FbAccountQueryApi;

/// Facebook Graph API implementation.
/// Uses GET to `https://graph2.facebook.com/v3.3/{uid}/picture?redirect=0`
/// to check if an account is live or dead based on the profile picture response.
pub struct FbGraphApi {
    /// Shared pool so all workers reuse HTTP clients/connections.
    pool: Arc<HttpClientPool>,
}

impl FbGraphApi {
    pub fn new(pool: Arc<HttpClientPool>) -> Self {
        Self { pool }
    }
}

impl FbAccountQueryApi for FbGraphApi {
    async fn query_info_account(
        &self,
        account_id: &str,
        proxy_url: Option<&str>,
        _timeout_secs: u64,
    ) -> Result<FbApiQueryResult> {
        // Timeout is baked into the pooled client; reuse it instead of rebuilding.
        let client = self.pool.get(proxy_url)?;

        let url = format!(
            "https://graph2.facebook.com/v3.3/{}/picture?redirect=0",
            account_id
        );

        let response = client.get(&url).send().await?;
        let body = response.text().await?;

        // Classify the response:
        // Live account → response contains "height" (has actual picture dimensions)
        // Dead account → response has no "height" (only is_silhouette + static gif URL)
        let status_code = if body.contains("\"height\"") {
            FbApiCallStatusCode::Success
        } else {
            FbApiCallStatusCode::Checkpoint
        };

        Ok(FbApiQueryResult::new(status_code))
    }
}
