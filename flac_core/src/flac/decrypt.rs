use crate::errors::FlacError;

pub fn decrypt_stream(_payload: &[u8], _key: &[u8]) -> Result<Vec<u8>, FlacError> {
    Err(FlacError::Unsupported(
        "FLAC stream decrypt not implemented yet".to_string(),
    ))
}
