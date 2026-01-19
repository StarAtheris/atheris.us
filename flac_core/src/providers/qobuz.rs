use crate::errors::FlacError;
use crate::providers::types::{ProviderTrack, StreamMetadata};

pub async fn resolve_track_by_isrc(_isrc: &str) -> Result<Vec<ProviderTrack>, FlacError> {
    Err(FlacError::Unsupported(
        "Qobuz provider not implemented yet".to_string(),
    ))
}

pub async fn fetch_stream_metadata(_track_id: &str) -> Result<StreamMetadata, FlacError> {
    Err(FlacError::Unsupported(
        "Qobuz stream metadata not implemented yet".to_string(),
    ))
}
