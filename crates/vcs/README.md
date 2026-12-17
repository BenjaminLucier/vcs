# vcs

[![CI](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/vcs.svg)](https://crates.io/crates/vcs)
[![docs.rs](https://img.shields.io/docsrs/vcs)](https://docs.rs/vcs)
[![MSRV](https://img.shields.io/crates/msrv/vcs)](https://blog.rust-lang.org/releases/)
[![License](https://img.shields.io/crates/l/vcs.svg)](#license)

A local, content-addressable version control system: core model, storage traits and filesystem
store.

`vcs` stores files by their BLAKE3 hash, describes snapshots as manifests mapping normalized
relative paths to content hashes, and attaches a trace to every revision.

```rust
use vcs::{Hash, Manifest, Trace};

let hash = Hash::of(b"hello\n");
let mut manifest = Manifest::new();
manifest.insert("hello.txt", hash);
assert_eq!(manifest.get("hello.txt"), Some(&hash));

let trace = Trace {
    summary: "Add hello.txt".to_owned(),
    intent: Some("task-42".to_owned()),
    ..Trace::default()
};
assert_eq!(trace.summary, "Add hello.txt");
```

## Model

- `Hash`: a 32-byte BLAKE3 digest, serialized as lowercase hex.
- `RevisionId`: a ULID string, sortable by creation time.
- `Manifest`: a `BTreeMap<String, Hash>` serialized as a JSON object.
- `Trace`: `summary`, `intent`, `verification` and `extra` metadata attached to a revision.
- `Revision`: an id, optional parent revision id, manifest hash and trace.

## Storage

`ObjectStore`, `ManifestStore` and `RevisionStore` describe the storage contract. Every
`ObjectStore` is a `ManifestStore`, because a manifest is stored as a JSON object under the hash
of its encoding.

`LocalStore` is the filesystem adapter:

```rust
use vcs::{LocalStore, ObjectStore};

let store = LocalStore::init("repo").expect("init");
let hash = store.put(b"hello\n").expect("put");
assert_eq!(store.get(&hash).expect("get"), b"hello\n");
```

It keeps objects in `.vcs/objects`, revision records in `.vcs/revisions` and the current revision
in `.vcs/HEAD`, with `init`, `open` and `discover` (walk up parent directories).

`snapshot_worktree` walks a working tree, stores each file's bytes and returns its manifest;
`read_worktree` does the same without writing to the store. Both skip `.git` and `.vcs`, honor
`.gitignore`, `.git/info/exclude` and `.vcsignore`, and normalize paths to relative UNIX paths.
`diff::diff` reports added, removed and modified paths between two manifests as `Change` values.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
