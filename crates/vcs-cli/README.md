# vcs-cli

[![CI](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/vcs-cli.svg)](#license)

The `vcs` command: a local content-addressable version control system.

```sh
vcs init
vcs commit -m "Add the first files" --intent "task-42"
vcs status
vcs log
```

`vcs` snapshots the working tree into a manifest, stores every file by its BLAKE3 hash under
`.vcs/objects`, and records each revision with a `Trace` summary and intent. `status`, `log` and
`commit` accept `--json`.

## Install

**macOS and Linux**, with [Homebrew](https://brew.sh):

```sh
brew install BenjaminLucier/tap/vcs
```

**With Rust**, from [crates.io](https://crates.io/crates/vcs-cli). Rust 1.88 or later is needed:

```sh
cargo install --locked vcs-cli
```

## Scope

Version 0.0.2 is local repositories only: `init`, `commit`, `status` and `log`. Manifest
diffing and three-way merge come later.

## Contributing

See [CONTRIBUTING.md](https://github.com/BenjaminLucier/vcs/blob/main/CONTRIBUTING.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
