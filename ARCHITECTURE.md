# Architecture

```
src/
  app/        joins the features: the window, the screens, which one shows
  features/   one folder per area a person uses
    settings/
      data/   models, repositories (a trait and its implementation), services
      ui/     state, screens, widgets
  core/       shared by all: theme, texts, errors, platform, widgets
tests/        mirrors src/, plus project/ (the rules) and screenshots/
tools/        merge_arb, which joins the texts
```

## Rules

Each of these fails a test or clippy when it is broken.

- `app` uses `features`, and `features` use `core`. Never the other way.
- A feature never uses another one. `app` passes one into the other as a slot:
  the welcome screen does not know what the settings controls are.
- Colors, sizes and times have a name in `core/theme`: `YuragiColors`,
  `YuragiSpacing::GAP_8`, `YuragiIcons::ARROW`. No number is written in a screen.
- Words live in `core/l10n/arb/<feature>/`, in English and Mexican Spanish.
- No file is longer than 300 lines.
- No `unwrap`, `expect` or `panic` in `src/`. What can fail returns
  `Result<_, Failure>`, and the person reads why.

## Accessibility

The goal is WCAG 2.2 AA. The tests measure:

- the contrast of every pair of colors, in the three themes;
- that nothing leaves the window sideways, also with everything at 200%;
- the focus ring: the audit walks each screen with the Tab key and reads the
  pixels, so a ring that is cut, covered, blurry or pale fails.

## Branches

`main` is stable. `dev` gathers finished work. Each batch has its own branch,
which starts from `dev` and returns to it when every check passes.
