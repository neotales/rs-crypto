# Repository guide

This repository is a virtual Cargo workspace containing three lockstep
crates: `neotales-crypto-file` (streaming `.vcrypt` v1 and `.age`
containers), `neotales-crypto-aesgcm`, and `neotales-crypto-aescbc`
(cross-language single-shot payload codecs). The root `Cargo.toml` has no
`[package]` table; version, edition, minimum Rust version, licence,
authors, and repository are inherited from `[workspace.package]`. See the
root `README.md` for the crate overview, profiles, and extraction notes,
and each crate's `README.md` for its public contract.

## Scope and invariants

- Keep changes scoped to the crate that owns the behaviour, and update
  that crate's README when its public behaviour changes.
- Package version is not wire version. The first release of each crate is
  package version `0.0.0-alpha.0`; the `.vcrypt` format version and both
  AES envelope format versions remain `1`, guarded by `crate_version()`
  and each crate's `tests/version.rs`. Do not change wire formats, test
  vectors, or format versions implicitly.
- All three crates are `#![forbid(unsafe_code)]` and keep zero library
  logging and terminal I/O.
- Shared dependencies are declared once in `[workspace.dependencies]`.
  The committed `Cargo.lock` is the tested dependency graph; declared
  requirements are what downstream resolution follows, so changing a
  requirement is a public compatibility decision — review it like an API
  change and never loosen a requirement silently.
- The `parallel` feature of `neotales-crypto-file` is on by default;
  `--no-default-features` selects the supported sequential path. Neither
  configuration may be left unable to compile or test.

## Toolchain and checks

The toolchain is pinned to Rust `1.100.0` (`rust-toolchain.toml`) and every
workspace member declares `rust-version = "1.100"`. Always build with the
committed lockfile (`--locked`). From a clean tree:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-targets --all-features
cargo test --locked --workspace --doc --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
cargo test --locked -p neotales-crypto-file --no-default-features --all-targets
cargo publish --dry-run --locked -p neotales-crypto-file
cargo publish --dry-run --locked -p neotales-crypto-aesgcm
cargo publish --dry-run --locked -p neotales-crypto-aescbc
```

`--all-targets` does not run doctests, so doctests are a separate pass.
The root and crate READMEs are compiled as doctests where included; a
sample that no longer compiles is a broken front door. The
`neotales-crypto-file` `age_cli_interop` test uses the system
`age`/`age-keygen` binaries when they are on `PATH` and skips cleanly when
they are not. Workflow helper scripts under `.github/scripts/` check the
lockstep version (`check-lockstep.vts`), every member's declared MSRV
(`check-msrv.vts`), and that every third-party action is pinned to a full
commit SHA (`check-action-pins.vts`); run `actionlint` over
`.github/workflows/` when changing workflows. For throwaway verification
builds, use a target directory outside the checkout and remove unpacked
packages afterwards.

## Versions and releases

All three crates share the single workspace version — bump
`[workspace.package] version` once to move them together, and never edit
a per-crate version. None of the crates has been published yet, so
installation from crates.io is unavailable until the first uploads
happen.

Automated publishing is disabled. `.github/workflows/release.yml` is a
manual `workflow_dispatch` dry-run rehearsal only: no tag trigger, no
publish job, no OIDC permission, and no build cache in any job. Each
crate's first `0.0.0-alpha.0` upload is a manual first shipment by an
authorized maintainer, once per crate, from a clean tree at a reviewed
commit (see `RELEASE.md`). Do not create or push a `v0.0.0-alpha.0` tag
for the first uploads, never republish a version that already exists on
crates.io, and never retry an ambiguous upload blindly. Enabling tagged
publishing later requires a separate reviewed change, made only after
all three first uploads exist and a trusted publisher is configured for
every crate; until then, do not add a tag trigger, an OIDC permission,
or a long-lived registry token to any workflow.

## CI constraints

- CI runs on every branch; do not add branch allowlists that would hide
  a failure until work lands. Path filters are acceptable only where a
  workflow already declares them.
- Every job carries an explicit `timeout-minutes` of at most 10. Split
  work into parallel lanes instead of lengthening a job.
- Pin every third-party action to a full 40-character commit SHA with a
  trailing version comment, and pin runner images to named versions
  rather than floating labels.
- Workflows hold `contents: read` only, check out with
  `persist-credentials: false`, and must not use `pull_request_target`
  or `workflow_run`.
- No build cache in privileged, OIDC, release, or publish jobs: those
  jobs pass `cache: "false"` to `.github/actions/setup-rust`. Ordinary
  CI jobs may restore a cache, but it is saved only on the default
  branch, never from a pull request.
- Manual dispatch of the release workflow is a dry run only and must
  never publish, whatever ref it is started from.
