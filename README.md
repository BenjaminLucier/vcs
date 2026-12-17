# vcs

[![CI](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/vcs.svg)](https://crates.io/crates/vcs)
[![docs.rs](https://img.shields.io/docsrs/vcs)](https://docs.rs/vcs)
[![GitHub release](https://img.shields.io/github/v/release/BenjaminLucier/vcs)](https://github.com/BenjaminLucier/vcs/releases/latest)
[![MSRV](https://img.shields.io/crates/msrv/vcs)](https://blog.rust-lang.org/releases/)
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

**With Rust**, from [crates.io](https://crates.io/crates/vcs). Rust 1.88 or later is needed:

```sh
cargo install --locked vcs
```

For the library, without the command's dependencies:

```sh
cargo add vcs --no-default-features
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
✓ 01MA0EPDSJKRYCAEXWHWZ3KT6X 3d5f60dc890f Add the first note 1 file
✓ clean
01MA0EPDSJKRYCAEXWHWZ3KT6X 3d5f60dc890f Add the first note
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
`✓ clean` when the working tree matches `HEAD`. `commit` and `log` show each revision's change id
and the first 12 digits of its hash.

Every command that returns data accepts `--json`:

- `vcs commit --json` prints the new revision: `hash`, `change_id`, `parent`, `manifest` and
  `trace`.
- `vcs status --json` prints an array of changes: `{"change":"added","path":"...","hash":"..."}`,
  `{"change":"removed","path":"...","hash":"..."}`, or
  `{"change":"modified","path":"...","old":"...","new":"..."}`.
- `vcs log --json` prints revisions newest first, each with its `trace`.

A closed pipe (`vcs log | head`) exits cleanly. Errors print `error: ...` to stderr and exit 1.

## How it works

The repository is plain files under `.vcs`:

```text
.vcs/
  HEAD                 current revision hash
  objects/ab/cdef...   files, manifests and revisions, each addressed by its BLAKE3 hash
```

- **Objects:** every file's bytes and every manifest's JSON are stored by the BLAKE3 hash of the
  bytes. Putting the same content twice is a no-op, so identical content has one object.
- **Manifests:** a sorted JSON object from relative UNIX paths (`src/main.rs`) to content hashes.
  Paths are normalized with `/` separators.
- **Revisions:** each revision is the JSON of a change id, the hash of its parent revision, the
  hash of its manifest object, and a `Trace`, stored as an object like everything else. Its hash
  covers its parent's hash, so history is a hash chain: altering any earlier revision, manifest or
  file changes every hash after it, and every read checks the bytes against their hash.
- **Change ids:** a ULID naming a piece of work. A rewrite (amend, rebase) is a new revision with
  a new hash but the same change id, so a change can be followed across rewrites while a hash pins
  exact content.
- **Traces:** `summary` is a plain-English summary, `intent` is the prompt, task id or trigger,
  `verification` is optional free-form JSON (a tautology receipt, a test exit code), and `extra`
  is arbitrary structured context.

`vcs` skips `.git` and `.vcs`, and honors `.gitignore`, `.git/info/exclude` and `.vcsignore`.

## From Rust

One crate is both the `vcs` command and its library: content hashes, change ids, manifests,
revisions, traces, storage traits, `LocalStore`, worktree scanning and manifest diffing. The
command is the default `cli` feature; a program that only uses the library turns it off, as
`cargo add vcs --no-default-features` does, and doesn't compile clap or the terminal crates. The
library is documented on [docs.rs](https://docs.rs/vcs).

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
objects; implemented for every `ObjectStore`) and `RevisionStore` (revisions as objects, plus
`HEAD`). Reads check every object's bytes against its hash and return `Error::CorruptObject` on a
mismatch. `LocalStore` is the filesystem adapter, with `init`, `open` and `discover` (walk up
parent directories). `snapshot_worktree` stores the working tree's
files and returns its manifest; `read_worktree` computes the manifest without writing anything;
and `diff::diff` compares two manifests.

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
