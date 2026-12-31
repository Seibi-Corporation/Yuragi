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
