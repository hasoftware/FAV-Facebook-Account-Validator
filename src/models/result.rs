use super::status::FbApiCallStatusCode;

/// Result of a Facebook API query.
#[derive(Debug, Clone)]
pub struct FbApiQueryResult {
    pub status_code: FbApiCallStatusCode,
}

impl FbApiQueryResult {
    pub fn new(status_code: FbApiCallStatusCode) -> Self {
        Self { status_code }
    }

    pub fn error() -> Self {
        Self {
            status_code: FbApiCallStatusCode::Error,
        }
    }
}
