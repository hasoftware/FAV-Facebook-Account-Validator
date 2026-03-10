use crate::models::FbApiQueryResult;
use anyhow::Result;

/// Trait for Facebook account query API.
pub trait FbAccountQueryApi: Send + Sync {
    /// Query account info by user ID.
    /// This is an async operation — implementations use reqwest.
    fn query_info_account(
        &self,
        account_id: &str,
        proxy_url: Option<&str>,
        timeout_secs: u64,
    ) -> impl std::future::Future<Output = Result<FbApiQueryResult>> + Send;
}
