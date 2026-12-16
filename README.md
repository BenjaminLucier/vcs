# vcs

[![CI](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/vcs.svg)](https://crates.io/crates/vcs)
[![crates.io](https://img.shields.io/crates/v/vcs-cli.svg)](https://crates.io/crates/vcs-cli)
[![GitHub release](https://img.shields.io/github/v/release/BenjaminLucier/vcs)](https://github.com/BenjaminLucier/vcs/releases/latest)
[![MSRV](https://img.shields.io/crates/msrv/vcs-cli)](https://blog.rust-lang.org/releases/)
[![License](https://img.shields.io/crates/l/vcs.svg)](#license)

A local, content-addressable version control system for the agent era.

`vcs` stores every file by its [BLAKE3](https://blake3.io) hash, records a snapshot as a manifest
mapping normalized relative paths to content hashes, and attaches a `Trace` to every revision
saying what changed, why, and what evidence verified it. It is a single Rust binary and library
with no server and no network: the repository lives in `.vcs` inside the working tree.

## Install

**macOS and Linux**, with [Homebrew](https://brew.sh):

```sh
brew install BenjaminLucier/tap/vcs
```

**With Rust**, from [crates.io](https://crates.io/crates/vcs-cli). Rust 1.88 or later is needed:

```sh
cargo install --locked vcs-cli
```

For the library:

```sh
cargo add vcs
```

## Quick start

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

## Commands

| Command | What it does |
|---|---|
| `vcs init [PATH]` | Create a repository at `PATH`, default `.` |
| `vcs commit -m <SUMMARY> [--intent <INTENT>] [--json]` | Snapshot the working tree, record a revision and move `HEAD` |
| `vcs status [--json]` | Show paths added, modified or removed since `HEAD` |
| `vcs log [--json]` | List revisions from `HEAD` back to the first |
| `vcs` | Print the tagline |
| `vcs --help`, `vcs --version` | Usage and version |

`status` prints one line per path with a letter: `A` added, `M` modified, `D` removed. It prints
`✓ clean` when the working tree matches `HEAD`.

Every command that returns data accepts `--json`:

- `vcs commit --json` prints the new revision: `id`, `parent`, `manifest` and `trace`.
- `vcs status --json` prints an array of changes: `{"change":"added","path":"...","hash":"..."}`,
  `{"change":"removed","path":"...","hash":"..."}`, or
  `{"change":"modified","path":"...","old":"...","new":"..."}`.
- `vcs log --json` prints revisions newest first, each with its `trace`.

A closed pipe (`vcs log | head`) exits cleanly. Errors print `error: ...` to stderr and exit 1.

## How it works

The repository is plain files under `.vcs`:

```text
.vcs/
  HEAD                 current revision ULID
  objects/ab/cdef...   raw content, addressed by its BLAKE3 hash
  revisions/<ulid>.json
```

- **Objects:** every file's bytes and every manifest's JSON are stored by the BLAKE3 hash of the
  bytes. Putting the same content twice is a no-op, so identical content has one object.
- **Manifests:** a sorted JSON object from relative UNIX paths (`src/main.rs`) to content hashes.
  Paths are normalized with `/` separators.
- **Revisions:** each revision is a ULID id, an optional parent revision id, the hash of its
  manifest object, and a `Trace`.
- **Traces:** `summary` is a plain-English summary, `intent` is the prompt, task id or trigger,
  `verification` is optional free-form JSON (a tautology receipt, a test exit code), and `extra`
  is arbitrary structured context.

`vcs` skips `.git` and `.vcs`, and honors `.gitignore`, `.git/info/exclude` and `.vcsignore`.

## Crates

| Crate | What it is |
|---|---|
| [`vcs`](crates/vcs) | The library: content hashes, revision ids, manifests, traces, storage traits, `LocalStore`, worktree scanning and manifest diffing |
| [`vcs-cli`](crates/vcs-cli) | The `vcs` command |

Both crates are released together at the same version. The library is documented on
[docs.rs](https://docs.rs/vcs).

### From Rust

```rust
use vcs::{Hash, LocalStore, Manifest, ManifestStore, ObjectStore};

let store = LocalStore::init(".").expect("init");
let hash = store.put(b"hello\n").expect("put");
assert_eq!(store.get(&hash).expect("get"), b"hello\n");

let mut manifest = Manifest::new();
manifest.insert("hello.txt", hash);
let manifest_hash = store.put_manifest(&manifest).expect("put manifest");
assert_eq!(store.get_manifest(&manifest_hash).expect("get manifest"), manifest);
```

The storage contract is three traits: `ObjectStore` (raw content), `ManifestStore` (manifests as
objects; implemented for every `ObjectStore`) and `RevisionStore` (revision records and `HEAD`).
`LocalStore` is the filesystem adapter. `snapshot_worktree` stores the working tree's files and
returns its manifest; `read_worktree` computes the manifest without writing anything; and
`diff::diff` compares two manifests.

## Version and roadmap

Version 0.0.2 is the local repository: core model, storage traits, filesystem CAS, ignore-aware
worktree snapshots, manifest diffing, and the `init`, `commit`, `status` and `log` commands.

Planned next: SQLite indexing, line-level diffs and three-way merge, branches, and import/export.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks CI runs and how to propose a change.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
