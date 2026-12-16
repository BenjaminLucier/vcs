# Changelog

All notable changes to this crate are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.1] - 2026-12-16

### Added

- `Hash`, a BLAKE3 content hash with hexadecimal and JSON serialization.
- `RevisionId`, a ULID revision identifier.
- `Manifest`, a sorted map from normalized relative paths to content hashes.
- `Trace`, extensible metadata attached to every revision.
- `Error` and `Result`, the crate's error types.
