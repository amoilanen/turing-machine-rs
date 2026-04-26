# What is a Turing machine?

A Turing machine is the smallest model of computation that is still "as
powerful as any computer". It was proposed in 1936 by Alan Turing in his
paper *On Computable Numbers, with an Application to the
Entscheidungsproblem*. The machine itself was never intended to be built.
It was a thought-experiment Turing used to argue about what computation
even *means* — long before a working digital computer existed.

The premise is disarmingly simple. Imagine an infinite paper tape divided
into cells, a read/write head positioned over one cell, and a little
state machine with a finite number of internal states. On every tick, the
machine looks at the symbol under the head, consults a fixed table of
rules indexed by `(current state, symbol)`, and from that table it learns
three things:

1. a symbol to write into the current cell,
2. whether to slide the head one cell left, one cell right, or keep it
   put, and
3. the new state to enter.

That's the entire machine. There is no arithmetic unit, no memory
hierarchy, no calling convention. And yet Turing showed that this device
can compute *anything* that any other physically realisable computer can
compute — a claim that, together with an equivalent proposal by Alonzo
Church, is now called the **Church–Turing thesis**.

## Why bother studying one today?

Three reasons make Turing machines worth an afternoon of your time even
if you will never write one again:

* **Foundations.** Every argument about what is or isn't computable —
  halting problem, undecidability, reductions — is usually phrased in
  terms of Turing machines. If you want to read those proofs you need to
  be comfortable with the notation.
* **Intuition about state.** Programming a Turing machine forces you to
  manage *everything* explicitly: no variables, no recursion, no stack,
  no types. Writing even a binary increment teaches you, viscerally, how
  much work your ordinary programming languages do on your behalf.
* **A minimal lens on complexity theory.** Big-O notation, `P` vs `NP`,
  space complexity — all defined in terms of the number of steps and
  tape cells a Turing machine uses. Concepts like "polynomial time" get
  a very concrete meaning when you can see the tape being scanned.

## The formal definition (the 7-tuple)

Formally, a deterministic single-tape Turing machine is a 7-tuple:

```
M = (Q, Σ, Γ, δ, q0, F_accept, q_reject)
```

Read left-to-right, that's:

| Symbol      | Meaning                                                                    |
|-------------|----------------------------------------------------------------------------|
| `Q`         | A finite set of **states** the machine can be in.                         |
| `Σ`         | The **input alphabet** — the symbols that may appear on the starting tape. |
| `Γ`         | The **tape alphabet** — a superset of `Σ` plus the blank and any scratch symbols. |
| `δ`         | The **transition function** `(state × tape symbol) → (state × tape symbol × move)`. |
| `q0 ∈ Q`    | The **start state**, where execution begins.                              |
| `F_accept ⊆ Q` | The **accepting states**. Landing in one halts the machine "yes".      |
| `q_reject ∈ Q` | The **rejecting state**. Landing here halts the machine "no".          |

The tape extends infinitely in at least one direction (two, in this
project). Every cell that has not been written starts out holding a
distinguished *blank* symbol, usually written `⊔` or `B` — in this
project it is the single character declared under `blank:`.

At each step the machine reads the symbol `a` under the head while in
state `q`. It then looks up `δ(q, a) = (q', a', m)` and (a) writes `a'`
into the current cell, (b) moves the head by `m ∈ {Left, Right, Stay}`,
and (c) transitions to state `q'`. There is **no** other mechanism — no
global registers, no subroutine stack, no "jump to line 17".

## Halting: what it means to be done

A Turing machine can halt in exactly three ways in this implementation:

1. **Accept.** The machine enters a state in `F_accept`.
2. **Reject.** The machine enters `q_reject` *or* reaches a
   `(state, symbol)` pair for which `δ` is not defined. The second case
   is an "implicit reject" — the machine is stuck and gives up.
3. **Non-halting.** The machine keeps transitioning forever. By the
   halting problem we cannot, in general, tell whether a given machine
   will halt. The interpreter in this repository therefore takes a
   `--max-steps` safety budget; exceeding it is not a classical halt but
   a bounded-execution cap.

Runtime rejection is **not** an error. It is a perfectly normal outcome
of a Turing machine computation: the answer to the decision problem is
"no".

## A tiny example you can trace in your head

To see the definition in action, consider a machine that adds `1` to a
unary number (a run of `1`s):

```
Q        = {q0, q_halt}
Σ        = {1}
Γ        = {1, ⊔}
blank    = ⊔
start    = q0
accept   = {q_halt}
δ(q0, 1) = (q0, 1, Right)      # walk right across the existing ones
δ(q0, ⊔) = (q_halt, 1, Stay)   # past the last one, write one more, accept
```

On input `1 1 1 ⊔ ⊔ …` (head at the leftmost `1`, state `q0`), the
machine walks right three times, reads a blank, writes a `1` in its
place, and halts in `q_halt`. The tape now reads `1 1 1 1` — the
successor function, in two rules and two states.

That exact program lives in this repository as
[`examples/unary_successor.tm`](../examples/unary_successor.tm). Every
other example is built from the same pieces — more states, more symbols,
more scanning back and forth — but there is never anything more
conceptually complex than "look up the row, write, move, jump".

## How this project maps to the definition

This is an *educational* interpreter. It mirrors the textbook 7-tuple as
closely as Rust's type system allows:

| Textbook              | In this project                                      |
|-----------------------|------------------------------------------------------|
| `Q`                   | `Program::states` — a `BTreeSet<StateId>`.           |
| `Σ`                   | `Program::input_alphabet`.                           |
| `Γ`                   | `Program::tape_alphabet` (always contains `blank`).  |
| `δ`                   | `Program::transitions` — a `BTreeMap<(StateId, Symbol), Transition>`. |
| `q0`                  | `Program::start`.                                    |
| `F_accept`            | `Program::accept` (a set, so multiple accept states are allowed). |
| `q_reject`            | `Program::reject`. If the program does not declare one, the parser synthesises `__reject__`. |

The two minor concessions to practice — allowing a set of accept states
and treating an undefined `δ(q, a)` as implicit reject — do not change
the computational power of the model. They just make small programs less
noisy to write.

## Where to go from here

* **[Program format](program-format.md)** — how to write your own `.tm`
  files.
* **[CLI reference](cli.md)** — how to run, trace, and step through
  programs with `tm`.
* **[Walkthrough: binary addition](walkthrough-binary-addition.md)** —
  a narrated tour of a non-trivial program.
* **[`examples/`](../examples/README.md)** — ten programs, ordered from
  simplest to hardest.
