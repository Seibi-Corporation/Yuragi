# Yuragi

A desktop diagram editor whose objects move and answer. Written in Rust.

You draw a switch and a lamp, connect them, and the lamp turns on. You keep the
pair as a widget and use it again in the next diagram.

![The start screen of Yuragi, with buttons to draw, open a diagram, or see the library and the lessons, and diagrams to start from](docs/images/welcome.png)

[Get it for Windows](#get-it-for-windows) · [See the video](docs/videos/yuragi.mp4) ·
[How fast it is](#how-fast-it-is) · [Support it](#support)

## See it move

**Draw.** Drag a figure, and the next ones come already joined.

![Four figures are drawn and joined, and a line follows the one that moves](docs/images/draw.gif)

**Try it.** Press F5 and the diagram works.

![A switch turns on a lamp, and a slider fills the meter of a motor](docs/images/try.gif)

**Animate it.** Each figure comes in, moves and goes out on a timeline, and the result is
saved as a video or a GIF.

![Three figures come in one after another, one turns, and all fade out, over their timeline](docs/images/film.gif)

**Think.** A mind map grows with Tab and Enter, without the mouse.

![A map about a trip gets its branches: food, travel and days](docs/images/ideas.gif)

The four together are in [a video of half a minute](docs/videos/yuragi.mp4), without sound.

## What you can do

| For | What there is |
|---|---|
| Diagrams | Figures, lines that go around things, lanes, UML, tables, mind maps and plans |
| Things that work | Switches, sliders, rules, gates, memories and a computer that runs your code |
| Movement | A timeline, your own curves, sound, and algorithms told step by step |
| Bring | draw.io, Mermaid, PlantUML, SQL, SVG, pictures and sheets of Excel or CSV |
| Take | PNG, SVG, PDF, GIF, MP4 and a web page |
| For everybody | 15 languages, light, dark and high contrast themes, and all of it with the keyboard |

[PROGRESS.md](PROGRESS.md) says what works today, and [LANGUAGE.md](LANGUAGE.md) how to
write animations.

<table>
<tr>
<td width="50%"><img src="docs/images/computer.png" alt="A processor runs a program and writes Hey! on a screen, with the lines that carry a signal in red"><br>A computer that runs your code</td>
<td width="50%"><img src="docs/images/logic.png" alt="An adder with two switches on, in the dark theme, and the lamp of the carry lit"><br>Gates, in the dark theme</td>
</tr>
<tr>
<td><img src="docs/images/plan.png" alt="A plan of six tasks over 22 days, with the ones that cannot be late marked"><br>A plan whose tasks move together</td>
<td><img src="docs/images/math.png" alt="The window of a formula, with its LaTeX on the left and how it looks on the right"><br>Formulas in LaTeX</td>
</tr>
<tr>
<td><img src="docs/images/library.png" alt="The library, with six widgets in two groups"><br>Your widgets, for any diagram</td>
<td><img src="docs/images/learn.png" alt="Six short lessons, each one with its drawing, and below them what each tool does"><br>Lessons where you do it yourself</td>
</tr>
</table>

## How fast it is

From the order to open until the first picture is in the window:

| What | How much |
|---|---:|
| Opens the first time, with nothing saved yet | 0.33 s |
| Opens the next times | 0.10 s |
| The slowest of 30 tries | 0.16 s |
| Memory, with the start screen | 141 MB |
| Processor while nothing moves | 0 % |
| The installer for Windows | 12 MB |

It was measured on Linux, in a cloud computer with two processors and no graphics card.
Yours will give other numbers: `python3 tools/measure_opening.py` measures it on Linux, and
`installer/measure.ps1` with the path of `yuragi.exe` on Windows.

With large diagrams, where each figure has its text and is joined to the one before it:

| Figures | Open the file | Save it | Prepare a frame, all in view | Export to SVG |
|---:|---:|---:|---:|---:|
| 100 | 0.1 ms | 0.2 ms | 0.8 ms | 5 ms |
| 1,000 | 1.0 ms | 0.8 ms | 4.2 ms | 30 ms |
| 5,000 | 5.5 ms | 3.8 ms | 12.2 ms | 149 ms |

Each number is the middle one of seven tries, on the same computer. What the graphics card then takes to paint is not in them. To measure it on yours:
`cargo test --release --test yuragi_tests speed_of_the_readme -- --ignored --nocapture`.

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
| `cargo test --test yuragi_tests readme_film_test -- --ignored`, then `tools/readme_films.sh` | Makes its GIFs and its video again |
| `cargo run -p merge_arb` | Joins the texts of `src/core/l10n/arb/` after you edit one |
| `cargo clippy --workspace --all-targets -- -D warnings` | Checks the code rules |
| `git config core.hooksPath .githooks` | Runs the checks before each commit and push |

[ARCHITECTURE.md](ARCHITECTURE.md) explains where everything goes.

## Support

Yuragi is free. If it helps you, a donation helps to keep making it and more
apps in Rust.

| Bitcoin (BTC) | Tether (USDT), only on BNB Smart Chain (BEP20) |
|:---:|:---:|
| <img src="docs/images/donate_bitcoin.png" width="200" alt="QR code of the Bitcoin address that is written below"> | <img src="docs/images/donate_usdt_bep20.png" width="200" alt="QR code of the USDT address on BNB Smart Chain that is written below"> |
| `16spvTKVFYFY1eogsqmbuLuLGo32LHqbB4` | `0x4ba450034fa2c16ce499269f9390d8696176d028` |

Look that the address in your wallet is the same as here. Money sent on another network
can be lost.

## License

Apache 2.0, see [LICENSE](LICENSE). The Outfit typeface has its own license, in
`assets/fonts/outfit/OFL.txt`, and so does Patrick Hand, in
`assets/fonts/patrick_hand/OFL.txt`. The letters of the formulas are the ones of KaTeX,
also with the SIL Open Font License, and come with the `ratex-katex-fonts` crate.
Everything else that the app carries is in
[installer/third_party_licenses.txt](installer/third_party_licenses.txt), made with
`cargo about generate installer/licenses.hbs -o installer/third_party_licenses.txt`.
