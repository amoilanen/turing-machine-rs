# Walkthrough: binary addition

This document follows [`examples/binary_addition.tm`](../examples/binary_addition.tm)
step by step. The program computes `a + b` for two big-endian binary
numerals separated by `#` — i.e. on input `101#11` (that's `5 + 3`) it
leaves `1000` (that's `8`) on the tape.

Reading this alongside `tm run ... --trace` is the best way to build
intuition for how a Turing machine performs arithmetic. You'll see that
"add two numbers" becomes a six-stage dance of scanning, flipping bits,
and scanning back.

## The idea

Binary addition on a TM is surprisingly awkward if you try to do it the
way you learned it in school — right-to-left carry propagation through
paired digits means you have to keep track of two positions in two
different parts of the tape simultaneously, which a single-head machine
really doesn't want to do.

The program instead uses a far simpler trick that trades speed for
clarity:

> While `b > 0`, decrement `b` and increment `a`. When `b` hits zero,
> erase `b` and the `#` separator. Whatever is left on the tape is
> `a + b`.

Binary increment and binary decrement each need only a single left-going
pass from the right end of their number, so the whole program becomes
"walk right, flip some bits, walk left, flip some bits, loop". No
per-digit pairing needed.

## States and layout

The tape during execution always looks like

```
<a> # <b> ⊔ ⊔ …
```

where `a` and `b` may shrink or grow as the program increments/decrements
them. The head ping-pongs across the `#` separator.

The program uses nine states, grouped by what the head is doing:

| Group            | States                                   | Head's job                                                  |
|------------------|------------------------------------------|-------------------------------------------------------------|
| Setup            | `q_init`                                 | Walk right over `a` to reach `#`.                           |
| Is `b` zero?     | `q_check_b`                              | Scan `b` for any `1`; if none, start cleanup.               |
| Decrement        | `q_find_b_end`, `q_dec`                  | Walk to the right end of `b`, then decrement from the right.|
| Increment        | `q_back_to_a`, `q_inc`                   | Walk back to the right end of `a`, then increment.          |
| Loop             | `q_goto_check`                           | Walk back to `#` to recheck `b`.                            |
| Cleanup          | `q_clean_b`, `q_halt`                    | Erase `b` and the `#`, then accept.                         |

## A trace excerpt

Let's run the program on `101#11` (`5 + 3`). The full trace is 42 steps.
Rather than reproduce it end-to-end, we'll dip into each interesting
phase.

```console
$ cargo run --bin tm --quiet -- run examples/binary_addition.tm --input '101#11' --trace --show-state
```

### Phase 1 — `q_init`: scan to the separator

```
step=0  state=q_init  head=+0  read='1'  ->  state=q_init write='1' move=R
step=1  state=q_init  head=+1  read='0'  ->  state=q_init write='0' move=R
step=2  state=q_init  head=+2  read='1'  ->  state=q_init write='1' move=R
step=3  state=q_init  head=+3  read='#'  ->  state=q_check_b write='#' move=R
```

The head starts at position 0 on the first digit of `a`. For each bit of
`a`, `q_init` rewrites the bit with itself (a no-op) and moves right.
The moment the head reads `#` it transitions into `q_check_b` without
rewriting or stopping — the `#` is left in place and the head is now
positioned at the first bit of `b`.

### Phase 2 — `q_check_b` / `q_find_b_end` / `q_dec`: subtract one from `b`

```
step=4  state=q_check_b   head=+4  read='1'  ->  state=q_find_b_end write='1' move=R
step=5  state=q_find_b_end head=+5 read='1'  ->  state=q_find_b_end write='1' move=R
step=6  state=q_find_b_end head=+6 read='_'  ->  state=q_dec write='_' move=L
step=7  state=q_dec        head=+5 read='1'  ->  state=q_back_to_a write='0' move=L
```

`q_check_b` looks for a `1` somewhere inside `b`. If it hits a trailing
blank first, `b` is all zeros and the program jumps to cleanup. Here it
sees a `1` immediately, so it hands off to `q_find_b_end`, which walks
to the trailing blank. On the blank it steps left into `q_dec`, which
now sits on the rightmost digit of `b`.

`q_dec` performs the standard binary decrement: flip trailing `0`s to
`1`s (that's the borrow propagating left) until you hit a `1`, then flip
that `1` to `0` and you're done. In this case the rightmost digit is
already `1`, so the decrement completes in a single flip: `b = 11 → 10`.

### Phase 3 — `q_back_to_a` / `q_inc`: add one to `a`

```
step=8  state=q_back_to_a head=+4  read='1'  ->  state=q_back_to_a write='1' move=L
step=9  state=q_back_to_a head=+3  read='#'  ->  state=q_inc write='#' move=L
step=10 state=q_inc       head=+2  read='1'  ->  state=q_inc write='0' move=L
step=11 state=q_inc       head=+1  read='0'  ->  state=q_goto_check write='1' move=R
```

`q_back_to_a` walks left through whatever's left of `b` and past the
`#`, then hands off to `q_inc` on the rightmost bit of `a`. The
increment is the mirror of the decrement: flip trailing `1`s to `0`s
(carry propagating left) until you hit a `0`, then flip that `0` to `1`.
Here `a = 101` becomes `110`. If the carry ever falls off the left end
of `a` (i.e. `q_inc` reads blank), the program writes a fresh leading
`1` into that blank and the number has grown one bit — this is how
`111 + 1` ends up as `1000`.

### Phase 4 — loop, loop, loop

`q_goto_check` now walks right back to `#` so `q_check_b` can do another
pass. The cycle repeats once more (`b = 10 → 01`, `a = 110 → 111`) and
one more time (`b = 01 → 00`, `a = 111 → 1000`). At that point `b` is
all zeros.

### Phase 5 — cleanup and halt

```
step=38 state=q_check_b  head=+6  read='_'  ->  state=q_clean_b write='_' move=L
step=39 state=q_clean_b  head=+5  read='0'  ->  state=q_clean_b write='_' move=L
step=40 state=q_clean_b  head=+4  read='0'  ->  state=q_clean_b write='_' move=L
step=41 state=q_clean_b  head=+3  read='#'  ->  state=q_halt     write='_' move=S
1000
state=q_halt steps=42
```

`q_check_b` scanned through `b = 00` without finding a `1` and hit the
trailing blank at position 6. That triggers the cleanup: `q_clean_b`
walks left erasing every digit of `b` (writing blanks), then erases the
`#` itself and transitions to `q_halt`.

The final tape, trimmed of blanks, is `1000` — the correct sum `5 + 3`.
The whole computation took 42 steps.

## Things to notice

A few observations that are worth pointing out explicitly — these
patterns show up in most non-trivial Turing machine programs:

* **Everything is local.** Each state has a simple, position-aware
  contract: "the head is at the first digit of `b`", "the head is at
  the right end of `a`", etc. The parser enforces no such contracts —
  they live in the `#` comments above each block. That is why picking
  good state names matters so much.
* **No shared state.** The program "remembers" it just decremented `b`
  by being in `q_back_to_a`; it "remembers" it's clean-up time by being
  in `q_clean_b`. With no variables, the state *is* the memory.
* **Carries are just loops.** A four-bit increment propagating a carry
  three positions looks, in the trace, like three `q_inc 1 -> q_inc 0 L`
  lines followed by one `q_inc 0 -> q_goto_check 1 R`. The machine
  doesn't know what "carry" means; it just keeps flipping until the
  pattern breaks.
* **Step counts are quadratic.** Each decrement on `b` costs `O(|b|)`
  scanning, each increment on `a` costs `O(|a|)`, and we do `b` rounds
  in total — so the whole program runs in `O(b · (|a| + |b|))` steps.
  This is fine for teaching but a real adder would of course do
  bit-paired carry propagation in `O(|a| + |b|)`. The point is not
  speed; the point is transparency.

## Run it yourself

```console
$ cargo run --bin tm -- run examples/binary_addition.tm --input '101#11'
1000

$ cargo run --bin tm -- run examples/binary_addition.tm --input '1111#1' --show-state
10000
state=q_halt steps=...

$ cargo run --bin tm -- run examples/binary_addition.tm --input '#' --show-state
# (empty tape — 0 + 0 = 0, represented as the empty binary numeral)
state=q_halt steps=3
```

For interactive exploration, replace `--input ...` with
`--input ... --step` and press `Enter` to advance one transition at a
time. That is by far the fastest way to build intuition if the
description above didn't quite click.
