use crate::errors::FlacError;

pub struct HttpClient;

impl HttpClient {
    pub fn new() -> Self {
        Self
    }

    pub async fn get_bytes(&self, _url: &str) -> Result<Vec<u8>, FlacError> {
        Err(FlacError::Unsupported(
            "network client not implemented yet".to_string(),
        ))
    }
}
