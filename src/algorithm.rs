//! Raw Chromaprint words for a whole track, as in `fpcalc -length 0 -raw -json`.
//! Supply mono signed 16-bit PCM at 11,025 Hz. The decoder first makes the
//! legacy 16 kHz track, then applies fpcalc's swresample settings. Letting
//! rusty-chromaprint resample that track internally changes some words.

use rusty_chromaprint::{Configuration, Fingerprinter};

pub fn hash(pcm: &[i16]) -> Result<Vec<u32>, &'static str> {
    let config = Configuration::preset_test2();
    let mut printer = Fingerprinter::new(&config);
    printer
        .start(config.sample_rate(), 1)
        .map_err(|_| "could not initialize Chromaprint")?;
    printer.consume(pcm);
    printer.finish();
    let words = printer.fingerprint();
    if words.is_empty() {
        return Err("audio track too short for Chromaprint");
    }
    Ok(words.to_vec())
}

#[cfg(test)]
mod tests {
    use super::hash;

    #[test]
    fn matches_fpcalc_on_four_second_sweep() {
        let pcm: Vec<_> = (0..4 * 11_025_i64)
            .map(|i| (i * i / 240 + i * 2400 - 32768) as i16)
            .collect();
        assert_eq!(
            hash(&pcm).unwrap(),
            [
                607122026, 539882346, 543814506, 543805803, 560594287, 560593271, 560593271,
                560593014, 560593014, 560560246, 594114678,
            ]
        );
    }

    #[test]
    fn rejects_empty_and_short_tracks() {
        assert!(hash(&[]).is_err());
        assert!(hash(&[0; 11_025]).is_err());
    }
}
