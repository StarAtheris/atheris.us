use crate::providers::types::ProviderTrack;

pub fn select_best_match(candidates: &[ProviderTrack]) -> Option<ProviderTrack> {
    candidates
        .iter()
        .cloned()
        .max_by_key(|track| track.quality_score)
}
