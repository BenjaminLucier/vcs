# Changelog

All notable changes to this crate are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.2] - 2026-12-16

### Added

- `ObjectStore`, `ManifestStore` and `RevisionStore` storage traits.
- `LocalStore`, a filesystem adapter storing content-addressed objects, JSON manifests, JSON
  revision records and `HEAD` under `.vcs`, with repository discovery.
- `snapshot_worktree` and `read_worktree`, which turn a working tree into a manifest while
  honoring `.gitignore`, `.git/info/exclude` and `.vcsignore`.
- `diff` and `Change`, for added, removed and modified paths between manifests.
- `Revision`, recording a manifest hash, its parent and its trace.

## [0.0.1] - 2026-12-16

### Added

- `Hash`, a BLAKE3 content hash with hexadecimal and JSON serialization.
- `RevisionId`, a ULID revision identifier.
- `Manifest`, a sorted map from normalized relative paths to content hashes.
- `Trace`, extensible metadata attached to every revision.
- `Error` and `Result`, the crate's error types.
