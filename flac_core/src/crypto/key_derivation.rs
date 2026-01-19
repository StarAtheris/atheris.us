use crate::errors::FlacError;

pub fn derive_key(_key_id: &str, _secret: &[u8]) -> Result<Vec<u8>, FlacError> {
    Err(FlacError::Unsupported(
        "key derivation not implemented yet".to_string(),
    ))
}
