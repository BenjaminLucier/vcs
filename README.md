# vcs

[![CI](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/vcs/actions/workflows/ci.yml)

A local, content-addressable version control system for the agent era.

`vcs` is a Rust library and command-line tool that stores every file by its
[BLAKE3](https://blake3.io) hash, records snapshots as manifests, and attaches a `Trace` to every
revision saying what changed, why, and what evidence verified it. Version 0.0.2 is a local
repository: content-addressed objects and JSON revision records under `.vcs`, with `init`,
`commit`, `status` and `log` commands.

## Use

```sh
vcs init
vcs commit -m "Add the first files" --intent "task-42"
vcs status
vcs log
```

`vcs` respects `.gitignore`, `.git/info/exclude` and `.vcsignore`, and skips `.git` and `.vcs`.
`status`, `log` and `commit` accept `--json` for scripts and agents.

## Crates

| Crate | What it is |
|---|---|
| [`vcs`](crates/vcs) | The library: content hashes, revision ids, manifests, traces and local storage |
| [`vcs-cli`](crates/vcs-cli) | The `vcs` command |

Both crates are released together at the same version.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks CI runs and how to propose a change.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
