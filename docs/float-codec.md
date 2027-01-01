# Float codec

Lossless, in chunks, from and to a flat array of 32-bit floats. All the numbers are
little-endian.

The array goes frame by frame, with its channels one beside another. A track of
animation has six: x, y, width, height, turn and opacity.

```rust
let codec = FloatCodec::new(6, FloatCodec::FRAMES)?;
let bytes = codec.encode(&values)?;

let reader = FloatReader::open(&bytes)?;
let some = reader.read(300..360)?; // Only the chunks of these frames.
let all = reader.decode()?;
```

## The file

| What | Bytes |
|---|---|
| `yflt` | 4 |
| Version, 1 | 1 |
| Channels, from 1 to 1024 | 2 |
| Frames of a chunk, from 1 to 65536 | 4 |
| Frames in all | 8 |
| For each chunk: its size, and its sum | 4 + 4 |
| The sum of all the above | 4 |
| The chunks, one after another | |

The sums are FNV-1a of 32 bits.

## A chunk

Its channels one after another, each one alone:

1. Each float becomes an integer that keeps the order: `bits | 1<<31` when it is not
   negative, and `!bits` when it is.
2. One byte says how each integer is guessed: 0, from nothing; 1, like the last one; 2,
   going on as the last two, `2a - b`. The writer tries the three and keeps the smallest.
3. One byte says how many zeros all the misses have at their end, and they are taken out.
4. The first integers, as many as the guess needs, go whole.
5. The misses, in groups of 32: each one folded so that the small ones are near zero,
   `(n << 1) ^ (n >> 31)`; one byte with the bits of the largest; and all of them with so
   many bits, from the lowest.

Everything is done with integers, so nothing is rounded: NaN, -0 and the infinities come
back with the same bits.
