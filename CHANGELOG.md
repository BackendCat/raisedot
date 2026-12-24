# Changelog

## 0.1.1

Documentation only; the library is unchanged.

- The README names the type of every argument (sizes are `u16`, dots are `i32`) and says that a loop over
  `0..canvas.rows()` proves `push_row`'s condition only together with `proofs/Lib.antt`, as `examples/framed` has it.
- New `docs/api.md`: every call with its clauses, how to name the specification (`Rattle.raisedot.specs`), the lemmas for callers.
- New `examples/prove`: two functions with clauses of their own, built and run by `tools/check-all.sh`.
- `README.md` follows the layout of the README standard; `examples/hello` is the example it shows.
- Added `CONTRIBUTING.md` and `SECURITY.md`.

## 0.1.0

First public version.
