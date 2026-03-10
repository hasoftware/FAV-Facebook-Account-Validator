use anyhow::Result;

use crate::http::{build_client, user_agent};
use crate::models::{IgApiCallStatusCode, IgApiQueryResult};
use super::traits::IgAccountQueryApi;

/// Instagram Web GraphQL API implementation.
/// Maps to C# `IGWebApi`.
/// Uses POST to `https://www.instagram.com/graphql/query` with PolarisProfilePageContentQuery.
pub struct IgWebApi;

impl IgWebApi {
    pub fn new() -> Self {
        Self
    }

    /// Build the form data payload for checking account by UID.
    /// Maps to C# `IGWebApi.CheckLiveDieUidFormData`.
    fn build_form_data(uid: &str) -> Vec<(&'static str, String)> {
        vec![
            ("av", "0".to_string()),
            ("__user", "0".to_string()),
            ("fb_api_caller_class", "RelayModern".to_string()),
            ("fb_api_req_friendly_name", "PolarisProfilePageContentQuery".to_string()),
            ("variables", format!("{{\"id\":\"{}\",\"render_surface\":\"PROFILE\"}}", uid)),
            ("server_timestamps", "true".to_string()),
            ("doc_id", "9539110062771438".to_string()),
        ]
    }
}

impl IgAccountQueryApi for IgWebApi {
    async fn query_info_account(
        &self,
        account_id: &str,
        proxy_url: Option<&str>,
        timeout_secs: u64,
    ) -> Result<IgApiQueryResult> {
        let client = build_client(proxy_url, timeout_secs)?;

        let mut request = client
            .post("https://www.instagram.com/graphql/query");

        // Add all web API headers
        for (key, value) in user_agent::web_api_headers() {
            request = request.header(key, value);
        }

        let form_data = Self::build_form_data(account_id);
        request = request.form(&form_data);

        let response = request.send().await?;
        let body = response.text().await?;

        // Classify the response
        let status_code = if body.contains("profile_pic_url\":") || body.contains("full_name\":") {
            IgApiCallStatusCode::Success
        } else if body.contains("execution error")
            || body.contains("require_login")
            || body.contains("user_not_found")
            || body.contains("\"user\":null")
            || body.contains("\"data\":null")
            || body.contains("\"users\":[]")
            || body.contains("spam")
            || body.contains("challenge_required")
            || body.contains("checkpoint_required")
            || body.contains("consent_required")
            || body.contains("\"is_private\":") && !body.contains("profile_pic_url\":")
        {
            IgApiCallStatusCode::Checkpoint
        } else {
            IgApiCallStatusCode::UnknownBlockType
        };

        Ok(IgApiQueryResult::new(status_code))
    }
}
