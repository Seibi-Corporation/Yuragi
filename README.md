# Yuragi

A desktop diagram editor whose objects move and answer. Written in Rust.

You draw a switch and a lamp, connect them, and the lamp turns on. You keep the
pair as a widget and use it again in the next diagram.

![The start screen of Yuragi, with buttons to draw, open a diagram, or see the library and the lessons, and diagrams to start from](docs/images/welcome.png)

## What you can do

**Animate a diagram.** Each figure comes in, moves and goes out on a timeline, and the
result is saved as a video or a GIF.

![Three figures joined by arrows over a timeline, with the movements of each one](docs/images/film.png)

**Try what you draw.** Press F5 and the diagram works: gates, memories, and even a small
computer that runs your code and writes on its screen.

![A processor that runs a program and writes Hey! on a screen, with the lines that carry a signal in red](docs/images/computer.png)

**See a signal go through.** In the light theme, the dark one or the high contrast one.

![An adder with two switches on, in the dark theme, and the lamp of the carry lit](docs/images/logic.png)

**Keep your parts.** What you draw once goes to your library, ready for any other diagram.

![The library, with six widgets in two groups](docs/images/library.png)

**Plan a project.** When a task takes longer, the ones that come after it move too.

![A plan of six tasks over 22 days, with the ones that cannot be late marked](docs/images/plan.png)

**Write formulas in LaTeX.** They are drawn sign by sign, as if by hand.

![The window of a formula, with its LaTeX on the left and how it looks on the right](docs/images/math.png)

There are also mind maps, lanes, UML, tables, algorithms told step by step, diagrams
from draw.io and Mermaid, and 15 languages. Everything can be done with the keyboard.
[PROGRESS.md](PROGRESS.md) says what works today, and [LANGUAGE.md](LANGUAGE.md) how to
write animations.

## Get it for Windows

For Windows 10 or 11, of 64 bits:

- [The Yuragi installer](https://github.com/Seibi-Corporation/Yuragi/releases/latest/download/yuragi_installer.exe)
  installs it only for you, without asking for permission. Your `.yuragi` diagrams open
  with a double click.
- [The portable ZIP](https://github.com/Seibi-Corporation/Yuragi/releases/latest/download/yuragi_portable.zip)
  has the app alone. Open `yuragi.exe`.

When it opens, the app asks GitHub if there is a new version, and sends nothing about you.
If there is one, it offers to update, or to say it again the next day.

The app has no paid signature yet, so Windows asks before it opens the first time:
choose *More info* and then *Run anyway*.

If something fails, what happened is in `errors.txt`, in `%LOCALAPPDATA%\yuragi\data`.
It stays in your computer until you send it.

## Make it yourself

You need Rust 1.95 or newer. On Linux, also the headers of ALSA, for the sound:
`sudo apt install libasound2-dev`.

```sh
cargo run --release
```

On Windows, `installer/pack.ps1` makes the two files above.

## Publish a version

1. Change `version` in `Cargo.toml`, as `1.2.0`, and join it to `main`.
2. The release workflow makes the installer, tries it and publishes it. Who has the app
   reads that there is a new version the next time that it opens.
3. If nobody should go on with an old one, change `mandatory` to `true` in
   [updates.json](updates.json), in `main`. There is no need of another version: the next
   time that an old app opens, it has to be updated. With `false`, each one chooses.

Without internet, or if GitHub does not answer, the app always opens.

## Work on it

| Command | What it does |
|---|---|
| `cargo test --workspace` | Runs the tests and writes screenshots to `build/screenshots/` |
| `cargo test --test yuragi_tests pictures_of_the_readme -- --ignored` | Makes the pictures of this page again |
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
Everything else that the app carries is in
[installer/third_party_licenses.txt](installer/third_party_licenses.txt), made with
`cargo about generate installer/licenses.hbs -o installer/third_party_licenses.txt`.
