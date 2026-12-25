# perceptual-chromaprint

Raw Chromaprint audio fingerprints in Rust using the Test2 preset.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-chromaprint.git perceptual-chromaprint
```

```rust
let silence = vec![0u8; 11025 * 2 * 8];
let signature = perceptual_chromaprint::hash(&silence).unwrap();
```

Pass nonempty, headerless mono PCM at 11,025 Hz as signed little-endian 16-bit samples. The byte count must be even.

The `Vec<u32>` contains raw fingerprint words in time order. A track too short to produce a word returns an error. Compare aligned sequences by averaging the Hamming distance between corresponding words.

Resample before hashing and use the same filter settings for all tracks. Different resampling filters can change individual words. The four-second sweep in the tests produces 11 words.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/darksv/rusty-chromaprint>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
