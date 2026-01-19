use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderTrack {
    pub id: String,
    pub isrc: String,
    pub title: String,
    pub artist: String,
    pub quality_score: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamMetadata {
    pub stream_url: String,
    pub cipher: String,
    pub key_id: Option<String>,
}
