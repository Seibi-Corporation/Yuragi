# Yuragi

A desktop diagram editor whose objects move and answer. Written in Rust.

You draw a switch and a lamp, connect them, and the lamp turns on. You keep the
pair as a widget and use it again in the next diagram.

**It is being built in the open and cannot draw yet.** [PROGRESS.md](PROGRESS.md)
says what works today.

## Run it

You need Rust 1.95 or newer.

```sh
cargo run
```

A Windows build is attached to every run of the CI workflow.

## Work on it

| Command | What it does |
|---|---|
| `cargo test --workspace` | Runs the tests and writes screenshots to `build/screenshots/` |
| `cargo run -p merge_arb` | Joins the texts of `src/core/l10n/arb/` after you edit one |
| `cargo clippy --workspace --all-targets -- -D warnings` | Checks the code rules |
| `git config core.hooksPath .githooks` | Runs the checks before each commit and push |

[ARCHITECTURE.md](ARCHITECTURE.md) explains where everything goes.

## License

Apache 2.0, see [LICENSE](LICENSE). The Outfit typeface has its own license, in
`assets/fonts/outfit/OFL.txt`.
