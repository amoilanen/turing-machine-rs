# Examples

Ten worked `.tm` programs, ordered from simplest to hardest. Every
example is covered by an end-to-end test in
[`tests/examples_e2e.rs`](../tests/examples_e2e.rs) that runs the
program on a known input and asserts both the final (trimmed) tape and
the halt outcome.

Run any example with:

```console
$ cargo run --bin tm -- run examples/<file>.tm --input '<tape>'
```

Add `--trace` for a per-step dump or `--step` for interactive stepping.

## Easy

| File | One-liner |
|---|---|
| [`unary_successor.tm`](unary_successor.tm)   | Adds `1` to a unary number (run of `1`s). Two states, two transitions — the minimum viable Turing program. |
| [`unary_predecessor.tm`](unary_predecessor.tm) | Subtracts `1` from a unary number. Rejects on `0`, where predecessor is undefined. |
| [`even_length.tm`](even_length.tm)            | Accepts binary strings of even length. A TM dressed up as a finite-state machine — two states flipping the parity bit. |
| [`binary_increment.tm`](binary_increment.tm)  | Big-endian binary `+1` with carry propagation. Demonstrates left-sweep bit flipping. |

## Medium

| File | One-liner |
|---|---|
| [`unary_addition.tm`](unary_addition.tm)      | Adds two unary numbers `a#b`. Bridges the `#` separator with a `1`, then erases the trailing `1` — a cute trick. |
| [`binary_addition.tm`](binary_addition.tm)    | Adds two big-endian binary numbers. Works by repeatedly incrementing `a` while decrementing `b`. Narrated step-by-step in [docs/walkthrough-binary-addition.md](../docs/walkthrough-binary-addition.md). |
| [`palindrome.tm`](palindrome.tm)              | Accepts binary palindromes. Erases and matches endpoints repeatedly — the textbook decide-a-language TM. |

## Hard

| File | One-liner |
|---|---|
| [`binary_multiplication.tm`](binary_multiplication.tm)   | Multiplies two big-endian binary numbers by repeated addition. Keeps an accumulator growing leftward into the blank region. |
| [`approx_sqrt.tm`](approx_sqrt.tm)                       | Computes `floor(sqrt(n))` for unary `n` by successive odd-number subtraction (`n = 1 + 3 + 5 + … + (2k-1) + r`). |
| [`matrix_multiplication.tm`](matrix_multiplication.tm)   | Multiplies two 2×2 matrices with unary entries. By far the most complex example — demonstrates how much state management a non-trivial algorithm demands in a Turing machine. |

## Input conventions

* **Unary numbers** are runs of `1`s. The number `3` is `111`. Zero is
  the empty string.
* **Binary numbers** are big-endian (most significant bit first) and
  non-empty. The number `5` is `101`.
* **Multi-argument inputs** use `#` as a separator: `a#b` for addition,
  multiplication, palindrome-with-scratch, etc.
* **Matrix multiplication** uses both separators: `,` between entries,
  `#` between matrices. A 2×2 matrix of zeros and ones is written
  `a11,a12,a21,a22` with each entry a unary tally.
