# Yuragi

A desktop diagram editor whose objects move and answer. Written in Rust.

You draw a switch and a lamp, connect them, and the lamp turns on. You keep the
pair as a widget and use it again in the next diagram.

It is being built in the open. [PROGRESS.md](PROGRESS.md)
says what works today, and [LANGUAGE.md](LANGUAGE.md) how to write animations.

## Run it

You need Rust 1.95 or newer. On Linux, also the headers of ALSA, for the sound:
`sudo apt install libasound2-dev`.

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

## Support

Yuragi is free. If it helps you, a donation helps to keep making it and more
apps in Rust.

- **Bitcoin (BTC):** `16spvTKVFYFY1eogsqmbuLuLGo32LHqbB4`
- **Tether (USDT), only on BNB Smart Chain (BEP20):**
  `0x4ba450034fa2c16ce499269f9390d8696176d028`. Money sent on another network
  can be lost.

## License

Apache 2.0, see [LICENSE](LICENSE). The Outfit typeface has its own license, in
`assets/fonts/outfit/OFL.txt`, and so does Patrick Hand, in
`assets/fonts/patrick_hand/OFL.txt`. The letters of the formulas are the ones of KaTeX,
also with the SIL Open Font License, and come with the `ratex-katex-fonts` crate.
