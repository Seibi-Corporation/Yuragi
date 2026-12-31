# The language of the animations

Each line says one thing. English and Spanish words can be mixed, and capitals
and accents do not matter. What follows a `#` is a note.

## Moments

`moment: what changes`. What a line does not say stays the same.

```
0%: size 60%, opacity 0%
50%: width 130%, height 80%, turn 5
100%: size 100%, turn 0, opacity 100%, curve past
```

| English | Spanish | What it is |
|---|---|---|
| `x`, `y` | `x`, `y` | How far, in parts of its own size. Down and right are positive |
| `width`, `height`, `size` | `ancho`, `alto`, `tamaño` | How large |
| `turn` | `gira` | Degrees |
| `opacity` | `opacidad` | From 0 % to 100 % |
| `curve` | `curva` | How it gets there |

Curves: `constant`, `in`, `out`, `soft`, `past`, `windup` (`constante`,
`entrada`, `salida`, `suave`, `rebasa`, `impulso`), or its four numbers:
`curve (0.3, 1.5, 0.6, 1)`.

Without a moment at 0 % or at 100 %, there it is at rest.

## Repeat

`repeat 3` (`repite 3`) plays the moments three times in the same seconds.

## Formulas

They are calculated at every moment, over the moments above. `t` goes from 0 to
1. A name that is not a word of the language keeps a number for later.

```
force = 40 * (1 - t)
y = y + force * sin(t * 720)
```

- Signs: `+ - * / ^ < >` and parentheses.
- The same in both: `sin`, `cos` (in degrees), `abs`, `min`, `max`.
- `sqrt`, `floor`, `mod`, `clamp`, `if`, `noise` (`raiz`, `entero`, `resto`,
  `entre`, `si`, `azar`). `noise` goes up and down with no order, always the
  same way.

## What it cannot do

It only moves a drawing. It cannot read or write files, use the network or run
anything, so opening the diagram of another person is safe. A result with no
sense, as a division by zero, changes nothing.

When something would flash more than three times in a second, the panel says so:
it can hurt some people.

# The timeline as text

The studio (Ctrl+Shift+T) writes the whole timeline as text, in the language of
the app, and moves what you change in it at once. You can copy it, and paste one
over the canvas. Times are in seconds.

```
film 5
stop 1, 2.5

"Idea" from 0 to 4
  at 0: pop 0.6
  at 3.4: leaves fade 0.6, curve soft
  turn: 1 = 0, 2 = 90 curve past
  color: 0 = blue, 3 = amber
sound "Koto" at 0, lasts 4, volume 60, fades 1.2
```

| English | Español | What it is |
|---|---|---|
| `film` | `película` | How long it is |
| `stop` | `parada` | Where it waits for you when you present it live |
| `"Idea" from … to …` | `desde … hasta …` | When a figure is seen. Two with the same name are told apart by the number after it |
| `at 1: pop 0.6` | `en 1: brotar 0.6` | A movement, and how long it takes. One of yours goes between quotes |
| `leaves` | `sale` | The movement takes it out |
| `opacity`, `size`, `x`, `y`, `turn`, `color` | `opacidad`, `tamaño`, `x`, `y`, `giro`, `color` | A value at each moment. `x` and `y` are in pixels |
| `sound "…" at …` | `sonido "…" en …` | A sound that is already in the timeline |
| `skips`, `lasts`, `volume`, `rises`, `fades`, `muted` | `salta`, `dura`, `volumen`, `entra`, `apaga`, `callado` | What is cut before, how long, how loud, and its ends |

Commas, colons and equals are only to read it better. `#` starts a comment.
