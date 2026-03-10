use crate::models::IgApiQueryResult;
use anyhow::Result;

/// Trait for Instagram account query APIs.
/// Maps to C# `IIGAccountQueryAPI` interface.
/// Both Web and Android API implementations must implement this trait.
pub trait IgAccountQueryApi: Send + Sync {
    /// Query account info by user ID.
    /// This is an async operation — implementations use reqwest.
    fn query_info_account(
        &self,
        account_id: &str,
        proxy_url: Option<&str>,
        timeout_secs: u64,
    ) -> impl std::future::Future<Output = Result<IgApiQueryResult>> + Send;
}

/// API version selection, matching the C# ComboBox options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiVersion {
    /// "API 1 - W" — Web GraphQL API
    Web,
    /// "API 2 - ADR" — Android API
    Android,
}

impl std::fmt::Display for ApiVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Web => write!(f, "API 1 - Web"),
            Self::Android => write!(f, "API 2 - Android"),
        }
    }
}
