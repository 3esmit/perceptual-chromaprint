# chromaprint

Version 0.1.0

Raw Chromaprint audio fingerprints in Rust using the Test2 preset.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| libchromaprint 1.5.1 | **47.25%** | 1.41×–2.10× | 4/4 | 4/4 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-chromaprint.git --branch main chromaprint
```

```rust
let silence = vec![0u8; 11025 * 2 * 8];
let signature = chromaprint::hash(&silence).unwrap();
```

Pass nonempty, headerless mono PCM at 11,025 Hz as signed little-endian 16-bit samples. The byte count must be even.

The `Vec<u32>` contains raw fingerprint words in time order. A track too short to produce a word returns an error. Compare aligned sequences by averaging the Hamming distance between corresponding words.

Resample before hashing and use the same filter settings for all tracks. Different resampling filters can change individual words.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. libchromaprint 1.5.1

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 4 s noise | **29.22% less** | 1.41× | 2,194.496 | 3,100.319 |
| 8 s filtered noise | **52.28% less** | 2.10× | 4,362.105 | 9,141.133 |
| 8 s gated noise | **47.94% less** | 1.92× | 4,360.919 | 8,376.805 |
| 16 s mixed noise | **46.56% less** | 1.87× | 8,185.651 | 15,316.869 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 4 s noise | 4109.0 | 5709.4 | 455.7 |
| 8 s filtered noise | 6346.5 | 15,979 | 229.2 |
| 8 s gated noise | 7665.4 | 17,435 | 229.3 |
| 16 s mixed noise | 11,527 | 27,675 | 122.2 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 4 s noise | 2179.5 | 3545.4 | 3.59 | 2.21 | 2.42 | 8.32 |
| 8 s filtered noise | 4280.3 | 9989.0 | 4.18 | 2.30 | 2.42 | 9.04 |
| 8 s gated noise | 4509.9 | 8922.3 | 4.18 | 2.30 | 2.42 | 9.04 |
| 16 s mixed noise | 9331.1 | 15,895 | 4.52 | 2.47 | 2.94 | 9.45 |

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

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

The inputs are mono PCM at 11,025 Hz in signed 16-bit samples.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

The wrapper feeds the whole track to a single `rusty-chromaprint` Test2 instance at its native sample rate, bypassing internal resampling. It returns the raw words directly, avoiding fingerprint compression and text encoding. When libchromaprint returns zero words for a short track, the Rust API reports a length error.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/darksv/rusty-chromaprint>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-chromaprint/blob/main/LICENSE).
