# vcs

[![CI](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml)
[![docs.rs](https://img.shields.io/docsrs/vcs)](https://docs.rs/vcs)
[![License](https://img.shields.io/crates/l/vcs.svg)](#license)

A local, content-addressable version control system: core model and storage.

`vcs` stores files by their BLAKE3 hash, describes snapshots as manifests mapping normalized
relative paths to content hashes, and attaches a trace to every revision.

```rust
use vcs::{Hash, Manifest};

let hash = Hash::of(b"hello\n");
let mut manifest = Manifest::new();
manifest.insert("hello.txt", hash);
assert_eq!(manifest.get("hello.txt"), Some(&hash));
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
