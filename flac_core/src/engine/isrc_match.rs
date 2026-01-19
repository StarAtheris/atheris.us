use crate::errors::FlacError;

pub fn normalize_isrc(input: &str) -> Result<String, FlacError> {
    let cleaned = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_uppercase();

    if cleaned.len() != 12 {
        return Err(FlacError::InvalidIsrc(input.to_string()));
    }

    Ok(cleaned)
}

pub fn isrc_matches(a: &str, b: &str) -> Result<bool, FlacError> {
    Ok(normalize_isrc(a)? == normalize_isrc(b)?)
}
