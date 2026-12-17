# Changelog

All notable changes to this crate are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.2] - 2026-12-16

### Added

- `vcs init`, `vcs commit`, `vcs status` and `vcs log` for local repositories.
- `--json` output for `commit`, `status` and `log`.
- Repository discovery from any directory inside the working tree.

## [0.0.1] - 2026-12-16

### Added

- The `vcs` command, with `--help` and `--version`, which prints its tagline.
- The terminal theme and clap styling every command uses.
