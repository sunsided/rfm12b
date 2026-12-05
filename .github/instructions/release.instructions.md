---
title: Crates and releases
applyTo: "**/Cargo.toml,release-plz.toml,.github/workflows/release-plz.yml,**/CHANGELOG.md"
summary: Crate metadata, a version for each crate, deny policy, release-plz and trusted publishing.
---

# Crates and releases

- Versions use SemVer 2.0, as Cargo interprets it. Pre-releases (`-rc.1`) are permitted.
  Build metadata (`+...`) is not permitted.
- Write a changelog entry under `[Unreleased]` for every user-visible change; mark breaking
  ones `[**breaking**]`. Do not bump versions by hand: release-plz does that. The release PR
  turns `[Unreleased]` into the version.
- Every publishable crate has `description`, `license`, `repository`, `readme`, `keywords`
  (5 or fewer) and `categories` (valid crates.io slugs). Every publishable crate also
  declares `rust-version`. Crates that you do not publish have `publish = false`.
- `rfm12b-commands` and `rfm12b` release together by design: they share the workspace
  version (`version.workspace = true`) and one release-plz `version_group`. `rfm12b` keeps
  the `vX.Y.Z` tags, which also carry the Wokwi chip. `rfm12b-commands` gets
  `rfm12b-commands-vX.Y.Z` tags. `rfm12b-sim` is never released.
- New dependencies must pass `cargo deny check`. They must have allowed licenses and no
  advisories. They must not come from git or from an unknown registry. Path dependencies of
  publishable crates have a `version`.
- `rust-version` is a signal, not a contract. You can raise it if this helps a dependency or
  a feature. A raise needs a minor release and a changelog note. Never raise it in a patch
  release.
- release-plz runs in git-only mode. It creates the tags and the GitHub Releases.
  `publish-crates-io.yml` publishes from the tag in the `crates-io` environment. It uses
  trusted publishing (`id-token: write`, no `CARGO_REGISTRY_TOKEN`). Keep this setup.
- Subject verbs do not set the bump (`release-plz.toml`): semver_check finds API breaks, and a `Breaking:`
  line of its own (or `BREAKING CHANGE:`) in the commit body marks a behavior break.
  release-plz adds no changelog entries: it skips every commit. In 0.x, an addition is a
  patch bump and a breaking change is a minor bump. A `custom_major_increment_regex` on a
  0.x crate is a bug. It moves the crate to 1.0.0.
