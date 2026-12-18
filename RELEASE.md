# Releasing

Automated publishing is **not enabled yet**. The only release workflow,
`.github/workflows/release.yml`, is a manual dry-run rehearsal:

- it runs on `workflow_dispatch` only — there is no tag trigger, no push
  trigger, and no publish job;
- no job holds an OIDC permission, and there is no long-lived crates.io
  token in GitHub secrets;
- no job in it restores or saves a build cache (both jobs pass
  `cache: "false"` to the Rust setup action);
- it runs the workspace checks, confirms the three crates share one
  lockstep version, and then runs `cargo publish --dry-run --locked` once
  for each crate by name. It never uploads anything, whatever ref it is
  started from.

## Packages and versions

This repository is a virtual Cargo workspace. The root `Cargo.toml` has no
`[package]` table, so package commands must always name a crate with `-p`.
The three publishable crates are:

| Crate | Directory |
| --- | --- |
| `neotales-crypto-file` | `neotales-crypto-file/` |
| `neotales-crypto-aesgcm` | `neotales-crypto-aesgcm/` |
| `neotales-crypto-aescbc` | `neotales-crypto-aescbc/` |

All three inherit one lockstep version from `[workspace.package] version`
in the root manifest. Bump that single value to move all three together;
never edit a per-crate version. The first release of each crate is
`0.0.0-alpha.0` (see below). The three crates do not depend on one another,
so their first uploads may happen in any order.

## First publish: manual, pending

None of the three crate names has been published to crates.io yet, so
installation from crates.io is unavailable until the first uploads below
have happened. crates.io trusted publishing cannot create a brand-new
crate: the OIDC exchange needs a crate that exists and a trusted publisher
configured on it.

The first version of each crate, `0.0.0-alpha.0`, is therefore uploaded by
hand, once per crate, by an authorized maintainer using the organisation's
manual first-upload procedure. That procedure and its credential are kept
outside this repository on purpose: no token, credential, or machine-local
path belongs in this repository, in a workflow, or in shell history. The
maintainer obtains the credential from the organisation credential store
and runs the equivalent of `cargo publish --locked -p <crate>` from a
clean tree at the reviewed commit.

For each crate, in order:

1. Confirm the reviewed commit is clean and the dry-run rehearsal below
   passes on that exact commit.
2. Hand the maintainer the exact commit and the one crate directory to
   upload. Stop if the crate name or that version already exists on
   crates.io, or if anything about the upload is ambiguous. Never retry
   the same version blindly.
3. After the upload, verify the public crates.io name, version, and
   checksum against the locally verified `.crate` archive for that crate.

Do **not** create or push a `v0.0.0-alpha.0` tag for the first uploads.
There is no tag trigger to serve it, and a tag must never be left around
pointing at a version that was uploaded by hand: if tagged publishing is
enabled later, that tag would fire a second, duplicate publish of a
version that already exists.

Once all three first uploads exist and are verified, the maintainer
configures a trusted publisher on each crate's crates.io settings:
owner `neotales`, repository `rs-crypto`, workflow filename
`release.yml`, and an empty environment. The environment field must match
what the future publish job sets (empty, unless the job is changed to set
the exact same name); a mismatch on either side fails the token exchange
and nothing else. Only then may the crate be switched to Trusted
Publishing Only mode, if desired.

## Dry-run rehearsal

Dispatch the `release` workflow manually, or run the same checks locally
from a clean tree. The per-package dry runs are the release gate; always
name the package, because an unqualified `cargo publish` at the virtual
workspace root has no package to publish:

```sh
cargo publish --dry-run --locked -p neotales-crypto-file
cargo publish --dry-run --locked -p neotales-crypto-aesgcm
cargo publish --dry-run --locked -p neotales-crypto-aescbc
```

A dry run packages and verifies each crate (including compiling the
packaged crate) and then aborts the upload, so it needs no credential and
changes nothing on crates.io. The workflow's `check` job additionally
runs formatting, Clippy, the full test suite and doctests, the Rustdoc
build with warnings denied, the `neotales-crypto-file` no-default-features
test, and a guard that the workspace still contains exactly the three
expected publishable crates at one shared version.

## Enabling automated publishing later

Turning on tagged publishing is a separate, reviewed change, made only
after all three manual first uploads above exist and every trusted
publisher is configured. That change must:

- add a `v*` tag trigger and a guard that the tag equals `v` plus the
  lockstep workspace version, failing otherwise;
- publish each crate explicitly by name (`cargo publish --locked -p
  <crate>`), one job or step per crate, never an unqualified root publish;
- give only the publish job `id-token: write`, pass `cache: "false"` to
  the Rust setup action there, and check on crates.io before uploading
  that a version is not already present, so a re-run cannot duplicate an
  upload;
- keep manual dispatch a dry run only: a dispatch must never reach the
  publish job, even when started from a tag.

Until that change is reviewed and merged, do not add an `id-token`
permission, a `CARGO_REGISTRY_TOKEN` secret, or a tag trigger to the
release workflow.

## Rules that stay regardless

- No publishing from a dirty tree or an unreviewed commit. Build the
  thing that will be named.
- No republishing a version: crates.io rejects it. If an upload was
  accepted and a later step fails, bump the lockstep version and release
  again from a new commit.
- `pull_request_target` and `workflow_run` are not used anywhere and must
  not be added; both can run untrusted code with credentials in scope.
- No build cache in privileged, OIDC, release, or publish jobs. In
  ordinary CI the cache restores on pull requests without saving; only
  the default branch saves (see `.github/actions/setup-rust`).

## Failure modes

| Symptom | Cause |
| --- | --- |
| Dry-run job: lockstep check fails | The workspace no longer contains exactly the three expected publishable crates at one shared version. Fix the manifests; do not loosen the guard. |
| Dry-run job: package verification fails | The packaged crate does not compile or test clean. Fix on a new commit and re-dispatch; never publish around it. |
| Manual upload: version already exists | That crate version was already uploaded, usually by an earlier manual attempt. Stop, verify what is on crates.io, and bump the lockstep version if a new upload is intended. |
| Manual upload: crate name is taken | Stop. A rename is a different repository setup, not a flag. |
| Future OIDC exchange fails (once enabled) | The crate does not exist yet, or the trusted publisher does not match: wrong repository, wrong workflow filename, or an environment set on only one side. |
