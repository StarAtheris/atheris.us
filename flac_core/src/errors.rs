use thiserror::Error;

#[derive(Debug, Error)]
pub enum FlacError {
    #[error("network error: {0}")]
    Network(String),
    #[error("provider error: {0}")]
    Provider(String),
    #[error("crypto error: {0}")]
    Crypto(String),
    #[error("invalid isrc: {0}")]
    InvalidIsrc(String),
    #[error("unsupported operation: {0}")]
    Unsupported(String),
}
