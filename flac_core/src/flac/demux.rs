use crate::errors::FlacError;

pub fn demux_flac(_payload: &[u8]) -> Result<Vec<u8>, FlacError> {
    Err(FlacError::Unsupported(
        "FLAC demux not implemented yet".to_string(),
    ))
}
