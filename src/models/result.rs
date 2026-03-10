use super::status::IgApiCallStatusCode;

/// Result of an Instagram API query.
/// Maps to the C# `IGApiQueryResult` / `BaseIgApiCallResult`.
#[derive(Debug, Clone)]
pub struct IgApiQueryResult {
    pub status_code: IgApiCallStatusCode,
}

impl IgApiQueryResult {
    pub fn new(status_code: IgApiCallStatusCode) -> Self {
        Self { status_code }
    }

    pub fn error() -> Self {
        Self {
            status_code: IgApiCallStatusCode::Error,
        }
    }
}
