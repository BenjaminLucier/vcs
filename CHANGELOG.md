# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.3](https://github.com/BenjaminLucier/vcs/compare/vcs-v0.0.2...v0.0.3) - 2026-12-17

### Changed

- **Breaking:** The library and the `vcs` command are one crate, `vcs`: `cargo install vcs`
  installs the command, and the library alone is `vcs` with `default-features = false`. `vcs-cli`
  is no longer released. Release tags are `v<version>`.
  ([#2](https://github.com/BenjaminLucier/vcs/pull/2))
- **Breaking:** Revisions are stored as objects, and a revision's parent is its parent's hash, so
  history is a hash chain and every read checks bytes against their hash (`Error::CorruptObject`).
  `RevisionId` is now `ChangeId`, a ULID that stays the same when a change is rewritten, and
  `HEAD` holds a revision hash. `commit` and `log` show the change id and a 12-digit hash, and
  `--json` adds `hash`.

## [0.0.2] - 2026-12-16

### Added

- `ObjectStore`, `ManifestStore` and `RevisionStore` storage traits.
- `LocalStore`, a filesystem adapter storing content-addressed objects, JSON manifests, JSON
  revision records and `HEAD` under `.vcs`, with repository discovery.
- `snapshot_worktree` and `read_worktree`, which turn a working tree into a manifest while
  honoring `.gitignore`, `.git/info/exclude` and `.vcsignore`.
- `diff` and `Change`, for added, removed and modified paths between manifests.
- `Revision`, recording a manifest hash, its parent and its trace.
- `vcs init`, `vcs commit`, `vcs status` and `vcs log` for local repositories (`vcs-cli`).
- `--json` output for `commit`, `status` and `log` (`vcs-cli`).
- Repository discovery from any directory inside the working tree (`vcs-cli`).

## [0.0.1] - 2026-12-16

### Added

- `Hash`, a BLAKE3 content hash with hexadecimal and JSON serialization.
- `RevisionId`, a ULID revision identifier.
- `Manifest`, a sorted map from normalized relative paths to content hashes.
- `Trace`, extensible metadata attached to every revision.
- `Error` and `Result`, the crate's error types.
- The `vcs` command, with `--help` and `--version`, which prints its tagline (`vcs-cli`).
- The terminal theme and clap styling every command uses (`vcs-cli`).
