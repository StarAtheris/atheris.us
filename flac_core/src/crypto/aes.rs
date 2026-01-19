use crate::errors::FlacError;

pub fn decrypt_aes(_ciphertext: &[u8], _key: &[u8], _iv: &[u8]) -> Result<Vec<u8>, FlacError> {
    Err(FlacError::Unsupported(
        "AES decrypt not implemented yet".to_string(),
    ))
}
