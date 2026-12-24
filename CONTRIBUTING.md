# Contributing

## Before a change

- Open an issue first for a change of a promise: a clause in `src/`, a definition in `specs/Lib.antt`, a theorem in
  `lemmas/`. Making a promise weaker, or adding a precondition, breaks callers' proofs. A stronger clause breaks none.
- The README's list of guarantees is the list of what is proved. Do not add a sentence that no clause, lemma or test backs.

## Setting up

[docs/verification.md](docs/verification.md) lists the tools: a Rattle compiler built at the pinned commit, Bazel through
Bazelisk, and for the plain-Rust tests `cargo` and `python3`. Link your Rattle checkout as `.cache/upstream`.

## Checks

```sh
tools/check-all.sh
```

It runs the documents' examples, the AnTT check of the definitions and lemmas, the plain-Rust tests, the comparison with
ratatui, the proved build with its tests, and the 15 planted bugs. It prints one line for each step, and says which steps it
skipped because a tool is missing. A change is ready when no step fails, and when you say which steps were skipped.

## Rules

- A new function gets its `requires` and `ensures`, and an entry in `specs/Allows.antt` if it allocates. The proved build
  refuses a function that allocates without one.
- A new theorem is checked by AnTT with no hole (`?`) and no `axiom`.
- A change to the drawing code needs a case in `tests/model` or `tests/plain`; a proof does not show that the
  specification is what a user wants.
- A new planted bug is a patch in `tests/refused` with a line in `expected.txt` that names where the build must stop.
- If you change an example, change the document that shows it: `tools/check-readme.py` compares them.
- Comments say why, not what. Text in code and documents is plain ASCII, except for AnTT's own symbols and real output.
- One change in one commit, with a one-line message that says what it does.
