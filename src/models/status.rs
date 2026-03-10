/// Status codes returned by Facebook API queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FbApiCallStatusCode {
    /// Account is live and accessible
    Success,
    /// Account is dead / checkpoint / not found
    Checkpoint,
    /// Network or proxy error (retryable)
    Error,
    /// Unknown response format
    UnknownBlockType,
    /// IP or account is blocked
    Blocked,
    /// Rate limited / spam detection
    LimitedSpam,
}

impl std::fmt::Display for FbApiCallStatusCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Success => write!(f, "Live"),
            Self::Checkpoint => write!(f, "Die"),
            Self::Error => write!(f, "Error"),
            Self::UnknownBlockType => write!(f, "Unknown"),
            Self::Blocked => write!(f, "Blocked"),
            Self::LimitedSpam => write!(f, "LimitedSpam"),
        }
    }
}
