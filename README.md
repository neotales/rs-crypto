# Neotales Crypto

Pure-Rust cryptographic primitives extracted from Vaelcrypt: streaming `.vcrypt` v1 and `.age` file containers, plus two cross-language single-shot payload codecs.

[![Neotales](https://github.com/neotales/brand/raw/main/assets/logo.png)](https://github.com/neotales/rs-crypto)

By [x0craft](https://github.com/x0craft).

<!-- badges: crates.io, docs.rs, CI. Add once the crate names and first versions exist on crates.io. -->

## Crates

| Crate | What it does |
| --- | --- |
| [`neotales-crypto-file`](neotales-crypto-file/README.md) | Streaming `.vcrypt` v1 (256 KiB AEAD chunks, 256-bit DEK) and standard `.age` containers, heterogeneous key slots `0x0001..=0x000A`, `export_to_age_stream`, default `parallel` feature |
| [`neotales-crypto-aesgcm`](neotales-crypto-aesgcm/README.md) | PBKDF2 + AES-GCM single-shot envelope, byte-compatible with `neotales/dn-crypto` and `neotales/js-crypto` |
| [`neotales-crypto-aescbc`](neotales-crypto-aescbc/README.md) | PBKDF2 + AES-CBC + HMAC encrypt-then-MAC single-shot envelope, byte-compatible with `neotales/dn-crypto` and `neotales/js-crypto` |

All three crates are `#![forbid(unsafe_code)]`, keep zero library logging and terminal I/O, and share one workspace version.

## Install

```sh
cargo add neotales-crypto-file
cargo add neotales-crypto-aesgcm
cargo add neotales-crypto-aescbc
```

For sequential-only chunk processing in `neotales-crypto-file`, use `--no-default-features` (drops the default `parallel` feature).

## Versioning: package version is not wire version

Every crate in this repository starts at package version `0.0.0-alpha.0`, the first crates.io release of each name. Package version is independent of wire format: `.vcrypt` format version, and both AES envelope format versions, remain `1`. Each crate exposes `crate_version()` returning its package version; each has a `tests/version.rs` guard pinning that string and the wire version `1`.

## Profiles and defaults

- `neotales-crypto-file`: `256 KiB` AEAD chunks, bounded parallelism at `>= 1 MiB` (`<= 16 MiB` in flight by default) under the default `parallel` feature; pre-KDF `OpenLimits`/`KdfBudget` bounds apply before key derivation.
- `neotales-crypto-aesgcm`: `EncryptOptions::default()` is `hardened()` (600,000 PBKDF2-SHA256 iterations); `dotnet_compat()` reproduces the .NET/JS profile (60,000 iterations).
- `neotales-crypto-aescbc`: same profile split. For .NET/JS wire parity one PBKDF2-derived key is shared by AES-CBC and HMAC, with HMAC verified in constant time before decryption; see the crate README before choosing it for new payloads.

## Extraction notes

These crates were extracted from [`vaelworks/vaelcrypt`](https://github.com/vaelworks/vaelcrypt) at commit `f8300010adbf9a636c3b2492b504ed8e54928267`, where they lived at `crates/neotales-crypto-{file,aesgcm,aescbc}` with `publish = false`. The `v0.0.0-alpha.0` and `v0.0.0-alpha.1` tags in that repository are Vaelcrypt workspace/CLI releases; they were never published versions of these crates (the names did not exist on crates.io at extraction). Implementation source, tests, and vector bytes are copied unchanged except for the enumerated items below.

The one observable behavior change is the package version: each `crate_version()` now returns `0.0.0-alpha.0` instead of the source workspace version `0.0.0-alpha.1`. Wire formats, features, exports, limits, error codes, and defaults are unchanged.

Enumerated differences from the source commit:

- Manifest and workspace metadata for this repository: version `0.0.0-alpha.0`, `authors = ["x0craft"]`, `repository` set to this repository, `publish = false` removed.
- Doc comments only, in `neotales-crypto-file/src/lib.rs`: an explicit "inspection is not verification" warning on `inspect_stream`, and partial-output-on-failure notes on `seal_stream` and `export_to_age_stream`. No signatures or code changed.
- One-line pre-existing bug fix, in `neotales-crypto-file/src/vcrypt.rs`: `PARALLEL_MIN_CHUNKS` was gated on the `parallel` feature but is referenced unconditionally in `open_chunks`, so the source commit does not compile with `--no-default-features` at all. The `#[cfg(feature = "parallel")]` attribute is removed; the constant's value and every default-feature code path are unchanged, and no-default mode now compiles and behaves sequentially as the feature declares.
- Crate READMEs adapted to the Neotales crate README shape (install lines, brand image, licence link), with cross-package and vector links made absolute so they resolve both on GitHub and on crates.io. Runnable examples are unchanged and run as doctests where included.
- A verbatim copy of the source MIT licence (`LICENSE.md`, naming both copyright holders) in each crate directory, so every packaged crate is self-contained.
- Added `tests/version.rs` in each crate (see "Versioning" above).
- One mode-aware expectation in `neotales-crypto-file/tests/vcrypt_v1.rs`: the truncation case asserts zero output bytes only under the default `parallel` feature, where both chunks share one batch. In sequential (`--no-default-features`) mode the batch size is 1, so the first authenticated chunk is written before the truncation is detected, matching the documented `open_stream` prefix semantics; the test asserts exactly that prefix instead. Library behavior is unchanged in both modes, and the default-mode assertion is byte-identical to the source.
- `argon2` dependency requirement resolved under central dependency policy: the source workspace pinned `=0.6.0` exactly, which is not in the central `exact_pins` allowlist (`rs/DEPENDENCY-POLICY.toml`), so this workspace declares the caret requirement `0.6.0` instead. The committed `Cargo.lock` pins `argon2 0.6.0`, the same resolved version the source workspace locked, so the resolved graph is unchanged; a future lockfile update that moves within `0.6.x` needs review.

## Verification

Release gates for this workspace:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
cargo test --locked -p neotales-crypto-file --no-default-features
cargo test --locked --doc --workspace
cargo package --locked -p neotales-crypto-file -p neotales-crypto-aesgcm -p neotales-crypto-aescbc
```

`neotales-crypto-file`'s `age_cli_interop` test exercises the system `age`/`age-keygen` binaries when they are on `PATH` and skips cleanly when they are not.

## Licence

[MIT](LICENSE.md)
