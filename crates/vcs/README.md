# vcs

[![CI](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml)
[![docs.rs](https://img.shields.io/docsrs/vcs)](https://docs.rs/vcs)
[![License](https://img.shields.io/crates/l/vcs.svg)](#license)

A local, content-addressable version control system: core model and storage.

`vcs` stores files by their BLAKE3 hash, describes snapshots as manifests mapping normalized
relative paths to content hashes, and attaches a trace to every revision.

```rust
use vcs::{LocalStore, ObjectStore};

let store = LocalStore::init(".").expect("init");
let hash = store.put(b"hello\n").expect("put");
assert_eq!(store.get(&hash).expect("get"), b"hello\n");
```

The `ObjectStore`, `ManifestStore` and `RevisionStore` traits describe the storage contract;
`LocalStore` keeps objects, manifests, revisions and `HEAD` under `.vcs` in a working tree.
`snapshot_worktree` and `read_worktree` turn a working tree into a manifest, respecting
`.gitignore`, `.git/info/exclude` and `.vcsignore`, and `diff` compares two manifests.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
