# vcs-cli

[![CI](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/vcs-cli.svg)](https://crates.io/crates/vcs-cli)
[![GitHub release](https://img.shields.io/github/v/release/BenjaminLucier/vcs)](https://github.com/BenjaminLucier/vcs/releases/latest)
[![MSRV](https://img.shields.io/crates/msrv/vcs-cli)](https://blog.rust-lang.org/releases/)
[![License](https://img.shields.io/crates/l/vcs-cli.svg)](#license)

The `vcs` command: a local content-addressable version control system.

```sh
vcs init
printf '# Notes\n' > README.md
vcs commit -m "Add the first note" --intent "task-42"
vcs status
vcs log
```

```text
✓ Initialized empty vcs repository in /work/notes/.vcs
✓ 01MA0EPDSJKRYCAEXWHWZ3KT6X Add the first note 1 file
✓ clean
01MA0EPDSJKRYCAEXWHWZ3KT6X Add the first note
```

## Install

**macOS and Linux**, with [Homebrew](https://brew.sh):

```sh
brew install BenjaminLucier/tap/vcs
```

**With Rust**, from [crates.io](https://crates.io/crates/vcs-cli). Rust 1.88 or later is needed:

```sh
cargo install --locked vcs-cli
```

## Commands

| Command | What it does |
|---|---|
| `vcs init [PATH]` | Create a repository at `PATH`, default `.` |
| `vcs commit -m <SUMMARY> [--intent <INTENT>] [--json]` | Snapshot the working tree, record a revision and move `HEAD` |
| `vcs status [--json]` | Show paths added, modified or removed since `HEAD` |
| `vcs log [--json]` | List revisions from `HEAD` back to the first |

`status` uses `A` for added, `M` for modified and `D` for removed, and prints `✓ clean` when the
working tree matches `HEAD`. `commit --json` prints the new revision, `status --json` an array of
changes, and `log --json` the revision history newest first.

`vcs` stores content and manifests by their BLAKE3 hash under `.vcs/objects`, revision records as
ULID-named JSON files under `.vcs/revisions`, and the current revision in `.vcs/HEAD`. It skips
`.git` and `.vcs`, and honors `.gitignore`, `.git/info/exclude` and `.vcsignore`.

## Scope

Version 0.0.2 is a local, zero-network repository: `init`, `commit`, `status` and `log`, with
manifest diffing for `status`. SQLite indexing, line-level diffs, three-way merge, branches and
import/export come later.

## Contributing

See [CONTRIBUTING.md](https://github.com/BenjaminLucier/vcs/blob/main/CONTRIBUTING.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
