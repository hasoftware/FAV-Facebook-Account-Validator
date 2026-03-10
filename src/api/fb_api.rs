use anyhow::Result;

use crate::http::build_client;
use crate::models::{FbApiCallStatusCode, FbApiQueryResult};
use super::traits::FbAccountQueryApi;

/// Facebook Graph API implementation.
/// Uses GET to `https://graph2.facebook.com/v3.3/{uid}/picture?redirect=0`
/// to check if an account is live or dead based on the profile picture response.
pub struct FbGraphApi;

impl FbGraphApi {
    pub fn new() -> Self {
        Self
    }
}

impl FbAccountQueryApi for FbGraphApi {
    async fn query_info_account(
        &self,
        account_id: &str,
        proxy_url: Option<&str>,
        timeout_secs: u64,
    ) -> Result<FbApiQueryResult> {
        let client = build_client(proxy_url, timeout_secs)?;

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
