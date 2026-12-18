# neotales-crypto-file

Pure-Rust, `#![forbid(unsafe_code)]` streaming file cryptography for `.vcrypt` v1 and standard `.age` containers.

[![Neotales](https://github.com/neotales/brand/raw/main/assets/logo.png)](https://github.com/neotales/rs-crypto)

By [x0craft](https://github.com/x0craft).

<!-- badges: crates.io, docs.rs, CI. Add once the crate name and first version exist on crates.io. -->

## Install

```sh
cargo add neotales-crypto-file@0.0.0-alpha.0
```

Installation from crates.io is unavailable until the first release is actually published; this prerelease is pending. Cargo does not normally select a prerelease for an unqualified `cargo add`, hence the explicit `@0.0.0-alpha.0`.

The default feature set includes `parallel` (bounded `rayon` batching for large inputs). Use `cargo add neotales-crypto-file@0.0.0-alpha.0 --no-default-features` for sequential chunk processing only.

`0.0.0-alpha.0` is this crate's package version. The `.vcrypt` wire format it writes is still version 1 (`format_version = 1`); package version and wire version are independent.

## What you can do 🔐

- **Write `.vcrypt` v1 chunked 256-bit DEK containers (`format_version = 1`):**
  - Single-pass chunked AEAD STREAM (`ChaCha20-Poly1305` / `AES-256-GCM`, default `256 KiB` chunks) with `SHA-256(header)` key-schedule and chunk-AAD binding plus constant-time `confirm_mac` key commitment.
  - Sequential execution below `1 MiB` and bounded `rayon` multi-core batching (`<= OpenLimits::max_in_flight_bytes`, default `16 MiB`) at `>= 1 MiB` (feature `parallel`, enabled by default).
  - Pure-Rust runtime SIMD dispatch (`AES-NI`/`ARMv8-CE` + `AVX2`/`NEON`); `AES-256-GCM` and PBKDF2-SHA-256 (`0x0007`) are wire-ready while FIPS 140-3 module validation stays in lab per project policy.
- **Seal to heterogeneous key slots (`0x0001..=0x000A`):**
  - `AgeMlKem768X25519` (`age1pq1...` via `hpke` X-Wing `ExportOnlyAead`), `AgeX25519`, `SshEd25519`, `SshRsa`, `PassphraseArgon2id`, `PassphraseScrypt`, `PassphrasePbkdf2Sha256` (`0x0007`), `Fido2HmacSecret` (`0x0008`, `HmacSecretDevice` trait boundary), `YubiKeyPivTagV2` / `Plugin` (`0x0009`), and `RecoveryKeyV1` (`0x000A`, `VCR1` Bech32m with 16-byte per-slot salt).
  - Pre-KDF `OpenLimits` + `KdfBudget` concurrency bounds and OpenSSH `<= 64` bcrypt rounds `DoS` guard (`MAX_SSH_BCRYPT_ROUNDS`).
- **🗂️ Interoperate with standard `.age` and stream `.vcrypt` v1 to `.age`:**
  - Binary and ASCII-armored `.age` via `neotales-age 0.1.0`, auto-detected by `open_stream` and `inspect_stream`. Note that `inspect_stream` does not authenticate what it reads; only a successful `open_stream` verifies metadata.
  - Direct streaming `.vcrypt` v1 -> `.age` export via `export_to_age_stream` with zero plaintext disk staging.
- **Apply post-quantum policy without library side effects:**
  - `PqcPolicy` (`WarnClassical`, `StrictEncryptOnly`, `StrictAll`) returning structured warnings/advisories with zero library logging or terminal I/O.
  - Cooperative `CancelFlag`, synchronous `ProgressEvent`s, and stable numeric/string `ErrorCode`s.

**Encrypt and decrypt a stream.** Generate an `age1pq1...` identity, seal a payload to its public key, then open it with the identity:

```rust
use std::io::Cursor;
use neotales_crypto_file::{
    DecryptOptions, EncryptOptions, Identity, KeyGenKind, SealTarget, UnlockCredential,
    generate_key, open_stream, seal_stream,
};

let keypair = generate_key(KeyGenKind::AgePq)?;
let identity = Identity::parse_age(keypair.private_pem_or_bech32.as_str()?)?;

let mut ciphertext = Vec::new();
seal_stream(
    Cursor::new(b"confidential payload"),
    &mut ciphertext,
    &[SealTarget::Recipient(&keypair.public)],
    EncryptOptions::default(),
)?;

let mut plaintext = Vec::new();
open_stream(
    Cursor::new(&ciphertext),
    &mut plaintext,
    &[UnlockCredential::Identity(&identity)],
    DecryptOptions::default(),
)?;
assert_eq!(plaintext, b"confidential payload");
# Ok::<(), neotales_crypto_file::Error>(())
```

## Polyglot canonical test vectors

Language-neutral `.vcrypt` v1 test vectors (for Rust, C#, Odin, and JS/TS parity) ship in this package under `vectors/` and are read by the test suite:

- [`vectors/vcrypt_v1_vectors.json`](https://github.com/neotales/rs-crypto/blob/dev/neotales-crypto-file/vectors/vcrypt_v1_vectors.json)
- [`vectors/multi_chunk_parallel_aes256gcm.vcrypt`](https://github.com/neotales/rs-crypto/blob/dev/neotales-crypto-file/vectors/multi_chunk_parallel_aes256gcm.vcrypt)
- [`vectors/multi_chunk_parallel_chacha20.vcrypt`](https://github.com/neotales/rs-crypto/blob/dev/neotales-crypto-file/vectors/multi_chunk_parallel_chacha20.vcrypt)

## Licence

[MIT](LICENSE.md)
