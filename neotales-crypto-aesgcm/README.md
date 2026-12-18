# neotales-crypto-aesgcm

Cross-language PBKDF2 + AES-GCM single-shot binary payload codec compatible with `neotales/dn-crypto` (`Neotales.Crypto.AesGcmEncryptionProvider`) and `neotales/js-crypto` (`encryptDotNetAesGcm` / `decryptDotNetAesGcm`).

[![Neotales](https://github.com/neotales/brand/raw/main/assets/logo.png)](https://github.com/neotales/rs-crypto)

By [x0craft](https://github.com/x0craft).

<!-- badges: crates.io, docs.rs, CI. Add once the crate name and first version exist on crates.io. -->

## Install

```sh
cargo add neotales-crypto-aesgcm@0.0.0-alpha.0
```

Installation from crates.io is unavailable until the first release is actually published; this prerelease is pending. Cargo does not normally select a prerelease for an unqualified `cargo add`, hence the explicit `@0.0.0-alpha.0`.

`0.0.0-alpha.0` is this crate's package version. The envelope wire format it reads and writes is still version 1 (`FORMAT_VERSION = 1`); package version and wire version are independent. `EncryptOptions::default()` is the hardened profile (600,000 PBKDF2-SHA256 iterations); `EncryptOptions::dotnet_compat()` reproduces the .NET/JS profile at 60,000 iterations.

## What you can do 🔐

- **Encrypt a small in-memory payload and decrypt it with the same password.** `#![forbid(unsafe_code)]`, zero logging, `zeroize 1.9.2` key and plaintext erasure.
- **🧩 Stay byte-compatible with .NET and JS.** Scope is small-to-medium in-memory payloads (`<= 64 MiB` default `OpenLimits::max_input_bytes`). Not intended for streaming large files; use [`neotales-crypto-file`](https://github.com/neotales/rs-crypto/blob/dev/neotales-crypto-file/README.md) for streaming or multi-recipient containers.
- **Pick a profile explicitly.** `EncryptOptions::dotnet_compat()` (`1/32/32/4/12/16`, `60_000` PBKDF2-SHA256 iterations) and `EncryptOptions::hardened()` (`600_000` iterations, `Default`).
- **Bound work before key derivation.** `parse_header()` and `decrypt()` validate all lengths, hash IDs, key sizes, and iteration bounds via `OpenLimits` (including `OpenLimits::dotnet_strict()`) before running PBKDF2 or allocating plaintext buffers.
- Language-neutral polyglot test vectors ship in this package at `vectors/vectors.json` and are covered by [`vectors/vectors.json`](https://github.com/neotales/rs-crypto/blob/dev/neotales-crypto-aesgcm/vectors/vectors.json).

**Encrypt with the .NET-compatible profile, decrypt under strict limits.** The hardened default is one call away:

```rust
use neotales_crypto_aesgcm::{decrypt, encrypt, EncryptOptions, OpenLimits};

let password = b"correct-horse-battery-staple";
let plaintext = b"hello from vaelcrypt";

// Encrypt using .NET / JS compatibility profile (60,000 iterations)
let envelope = encrypt(password, plaintext, &EncryptOptions::dotnet_compat())?;
let recovered = decrypt(password, &envelope, &OpenLimits::dotnet_strict())?;
assert_eq!(recovered.as_slice(), plaintext);

// Or encrypt using the hardened default (600,000 iterations)
let hardened_env = encrypt(password, plaintext, &EncryptOptions::default())?;
let recovered_hardened = decrypt(password, &hardened_env, &OpenLimits::default())?;
assert_eq!(recovered_hardened.as_slice(), plaintext);
# Ok::<(), neotales_crypto_aesgcm::Error>(())
```

## Licence

[MIT](LICENSE.md)
