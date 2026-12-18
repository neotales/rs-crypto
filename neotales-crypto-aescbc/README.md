# neotales-crypto-aescbc

Cross-language PBKDF2 + AES-CBC + Encrypt-then-MAC (HMAC) single-shot binary payload codec compatible with `neotales/dn-crypto` (`Neotales.Crypto.AesCbcEncryptionProvider`) and `neotales/js-crypto` (`encryptDotNetAes256CbcHmac` / `decryptDotNetAes256CbcHmac`).

[![Neotales](https://github.com/neotales/brand/raw/main/assets/logo.png)](https://github.com/neotales/rs-crypto)

By [x0craft](https://github.com/x0craft).

<!-- badges: crates.io, docs.rs, CI. Add once the crate name and first version exist on crates.io. -->

## Install

```sh
cargo add neotales-crypto-aescbc@0.0.0-alpha.0
```

Installation from crates.io is unavailable until the first release is actually published; this prerelease is pending. Cargo does not normally select a prerelease for an unqualified `cargo add`, hence the explicit `@0.0.0-alpha.0`.

`0.0.0-alpha.0` is this crate's package version. The envelope wire format it reads and writes is still version 1 (`FORMAT_VERSION = 1`); package version and wire version are independent. `EncryptOptions::default()` is the hardened profile (600,000 PBKDF2-SHA256 iterations); `EncryptOptions::dotnet_compat()` reproduces the .NET/JS profile at 60,000 iterations.

## What you can do 🔐

- **Encrypt a small in-memory payload with authenticated metadata and decrypt it with the same password.** `#![forbid(unsafe_code)]`, zero logging, `zeroize 1.9.2` key and plaintext erasure.
- **🧩 Stay byte-compatible with .NET and JS.** Designed for small-to-medium in-memory payloads (`<= 64 MiB` input, `<= 1 MiB` authenticated metadata). For `.NET`/`JS` wire parity, a single PBKDF2-derived key is shared for both AES-CBC and HMAC; HMAC is verified in constant time (`subtle::ConstantTimeEq`) strictly before AES-CBC decryption and PKCS#7 unpadding. Prefer [`neotales-crypto-file`](https://github.com/neotales/rs-crypto/blob/dev/neotales-crypto-file/README.md) for streaming large files and [`neotales-crypto-aesgcm`](https://github.com/neotales/rs-crypto/blob/dev/neotales-crypto-aesgcm/README.md) for new single-shot payloads.
- **Pick a profile explicitly.** `EncryptOptions::dotnet_compat()` (`1/8/32/4/4`, `60_000` PBKDF2-SHA256 iterations) and `EncryptOptions::hardened()` (`32`-byte salt, `600_000` iterations, `Default`).
- **Bound work before key derivation.** `parse_header()` and `decrypt()` validate all lengths, metadata bounds, block alignment, hash IDs, key sizes, and iteration counts via `OpenLimits` (including `OpenLimits::dotnet_strict()`) before running PBKDF2 or allocating plaintext buffers.
- Language-neutral polyglot test vectors ship in this package at `vectors/vectors.json` and are covered by [`vectors/vectors.json`](https://github.com/neotales/rs-crypto/blob/dev/neotales-crypto-aescbc/vectors/vectors.json).

**Encrypt with metadata under the .NET-compatible profile, then open it:**

```rust
use neotales_crypto_aescbc::{decrypt, encrypt, EncryptOptions, OpenLimits};

let password = b"correct-horse-battery-staple";
let plaintext = b"hello from vaelcrypt";
let metadata = b"v1:meta";

// Encrypt using .NET / JS compatibility profile (1/8/32/4/4 @ 60,000 iterations)
let envelope = encrypt(password, plaintext, metadata, &EncryptOptions::dotnet_compat())?;
let opened = decrypt(password, &envelope, &OpenLimits::dotnet_strict())?;
assert_eq!(opened.plaintext.as_slice(), plaintext);
assert_eq!(opened.metadata.as_slice(), metadata);
# Ok::<(), neotales_crypto_aescbc::Error>(())
```

## Licence

[MIT](LICENSE.md)
