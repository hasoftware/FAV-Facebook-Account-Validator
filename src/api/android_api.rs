use anyhow::Result;

use crate::http::{build_client, user_agent};
use crate::models::{IgApiCallStatusCode, IgApiQueryResult};
use super::traits::IgAccountQueryApi;

/// Instagram Android API implementation.
/// Uses GET to `https://i.instagram.com/api/v1/users/{id}/info/` with Samsung UA.
pub struct IgAndroidApi;

impl IgAndroidApi {
    pub fn new() -> Self {
        Self
    }
}

impl IgAccountQueryApi for IgAndroidApi {
    async fn query_info_account(
        &self,
        account_id: &str,
        proxy_url: Option<&str>,
        timeout_secs: u64,
    ) -> Result<IgApiQueryResult> {
        let client = build_client(proxy_url, timeout_secs)?;

        let url = format!("https://i.instagram.com/api/v1/users/{}/info/", account_id);

        let response = client
            .get(&url)
            .header("User-Agent", user_agent::SAMSUNG_ANDROID_UA)
            .send()
            .await?;

        let body = response.text().await?;

        // Classify the response
        let status_code = if body.contains("username\":") || body.contains("profile_pic_url\":") {
            IgApiCallStatusCode::Success
        } else if body.contains("user_not_found")
            || body.contains("login_required")
            || body.contains("challenge_required")
            || body.contains("checkpoint_required")
            || body.contains("consent_required")
            || body.contains("\"user\":null")
            || body.contains("not_found")
            || body.contains("spam")
            || body.contains("invalid_user")
        {
            IgApiCallStatusCode::Checkpoint
        } else {
            IgApiCallStatusCode::UnknownBlockType
        };

        Ok(IgApiQueryResult::new(status_code))
    }
}
