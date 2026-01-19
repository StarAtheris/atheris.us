use flac_core::errors::FlacError;
use flac_core::providers::types::ProviderTrack;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentProgress {
    pub segment_index: u32,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub track_id: String,
    pub percent: f32,
    pub segments: Vec<SegmentProgress>,
}

pub async fn resolve_track_by_isrc(_isrc: String) -> Result<ProviderTrack, FlacError> {
    Err(FlacError::Unsupported(
        "resolve_track_by_isrc not implemented yet".to_string(),
    ))
}

pub async fn download_track(
    _provider_track: ProviderTrack,
    _output_path: String,
) -> Result<(), FlacError> {
    Err(FlacError::Unsupported(
        "download_track not implemented yet".to_string(),
    ))
}

pub async fn start_download(_url: String, _save_path: String) -> Result<String, FlacError> {
    Err(FlacError::Unsupported(
        "start_download not implemented yet".to_string(),
    ))
}
