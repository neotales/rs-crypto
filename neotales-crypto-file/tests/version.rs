//! First-release package version guard.
//!
//! `0.0.0-alpha.0` is the crates.io package version of this crate's first
//! release from `neotales/rs-crypto`, as required for a crate imported into a
//! new registry namespace. It is deliberately not the source workspace
//! version (`0.0.0-alpha.1` in `vaelworks/vaelcrypt`, where this crate was
//! unpublished), so `crate_version()` observably changes on extraction.
//! The `.vcrypt` wire format version stays `1` and is unrelated.

use neotales_crypto_file::{VCRYPT_FORMAT_VERSION, crate_version};

#[test]
fn crate_version_is_first_release_package_version() {
    assert_eq!(crate_version(), "0.0.0-alpha.0");
    assert_eq!(crate_version(), env!("CARGO_PKG_VERSION"));
}

#[test]
fn wire_format_version_is_independent_of_package_version() {
    assert_eq!(VCRYPT_FORMAT_VERSION, 1);
}
