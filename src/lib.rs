#![doc = include_str!("../README.md")]
//! Raw Chromaprint words for a whole track using the Test2 preset.
#![forbid(unsafe_code)]

mod algorithm;

/// Return raw fingerprint words for headerless mono PCM at 11,025 Hz.
///
/// Supply signed little-endian 16-bit samples. Empty data, partial samples
/// and tracks too short to produce a fingerprint are errors.
pub fn hash(data: &[u8]) -> Result<Vec<u32>, &'static str> {
    if data.is_empty() || !data.len().is_multiple_of(2) {
        return Err("expected whole PCM samples");
    }
    let pcm: Vec<_> = data
        .chunks_exact(2)
        .map(|s| i16::from_le_bytes([s[0], s[1]]))
        .collect();
    algorithm::hash(&pcm)
}

#[cfg(test)]
mod tests {
    use super::hash;

    #[test]
    fn rejects_empty_partial_and_short_inputs() {
        assert_eq!(hash(&[]), Err("expected whole PCM samples"));
        assert_eq!(hash(&[0]), Err("expected whole PCM samples"));
        assert_eq!(
            hash(&[0; 22_050]),
            Err("audio track too short for Chromaprint")
        );
    }

    #[test]
    fn reads_signed_little_endian_audio() {
        let data: Vec<_> = (0..4 * 11_025_i64)
            .flat_map(|i| ((i * i / 240 + i * 2400 - 32768) as i16).to_le_bytes())
            .collect();
        let words = hash(&data).unwrap();
        assert_eq!(words.len(), 11);
        assert_eq!(words[0], 607122026);
        assert_eq!(words[10], 594114678);
    }
}
