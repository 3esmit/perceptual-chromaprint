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

## Implementation notes

The wrapper feeds the whole track to a single `rusty-chromaprint` Test2 instance at its native sample rate, bypassing internal resampling. It returns the raw words directly, avoiding fingerprint compression and text encoding. When libchromaprint returns zero words for a short track, the Rust API reports a length error.

## Performance and resource use

The v7 run checked all 4 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. The inputs are mono PCM at 11,025 Hz in signed 16-bit samples.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and libchromaprint 1.5.1

All 4 outputs matched. Rust had a lower median in 4 of 4 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4 s noise | 1108.2 | 2194.5 | 4109.0 | 3100.3 | 5709.4 | 1.413× | 455.7 |
| 8 s filtered noise | 2278.6 | 4362.1 | 6346.5 | 9141.1 | 15,979 | 2.096× | 229.2 |
| 8 s gated noise | 2166.4 | 4360.9 | 7665.4 | 8376.8 | 17,435 | 1.921× | 229.3 |
| 16 s mixed noise | 4175.8 | 8185.7 | 11,527 | 15,317 | 27,675 | 1.871× | 122.2 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4 s noise | 2179.5 | 3545.4 | 3.59 | 2.21 | 2.42 | 8.32 |
| 8 s filtered noise | 4280.3 | 9989.0 | 4.18 | 2.30 | 2.42 | 9.04 |
| 8 s gated noise | 4509.9 | 8922.3 | 4.18 | 2.30 | 2.42 | 9.04 |
| 16 s mixed noise | 9331.1 | 15,895 | 4.52 | 2.47 | 2.94 | 9.45 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4 s noise | 88,200 | 988,544 | 988,544 | 50 / 15 | 991,208 | 44 |
| 8 s filtered noise | 176,400 | 1,339,156 | 1,339,156 | 82 / 18 | 1,344,944 | 172 |
| 8 s gated noise | 176,400 | 1,339,156 | 1,339,156 | 82 / 18 | 1,344,944 | 172 |
| 16 s mixed noise | 352,800 | 1,516,072 | 1,516,072 | 147 / 19 | 1,528,100 | 432 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4 s noise | 2764.5 | 38.33 | 1989.3 | 190.1 | 99.99% | 22 | 2244 | 1 |
| 8 s filtered noise | 6423.0 | 38.57 | 4280.3 | 0 | 99.28% | 11 | 3058 | 1 |
| 8 s gated noise | 4836.9 | 38.58 | 4118.9 | 391.0 | 100.01% | 11 | 3058 | 0 |
| 16 s mixed noise | 10,668 | 41.10 | 8599.9 | 731.3 | 100.00% | 7 | 1610 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 4 s noise | 2.01 | 3.19 | 2.37 | 132 | 0 |
| 8 s filtered noise | 2.09 | 3.19 | 2.37 | 132 | 0 |
| 8 s gated noise | 2.09 | 3.19 | 2.37 | 132 | 0 |
| 16 s mixed noise | 2.14 | 3.70 | 2.88 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4 s noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 8 s filtered noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 8 s gated noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 16 s mixed noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Other implementations in the earlier benchmark</summary>

The following timings come from the previous comparison on its standard input. They are kept separate because the measurement sessions and some output formats differ.

| Earlier input | Implementation | Median µs | p95 µs | Output or scope |
| --- | --- | ---: | ---: | ---: |
| Filtered noise (8s, 11025 Hz) | rusty-chromaprint 0.3.0 | 3695.6 | 5013.7 | no difference recorded |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/darksv/rusty-chromaprint>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-chromaprint/blob/99c89f5001a1cff4418ba317b9c96bce79138dfd/LICENSE).
