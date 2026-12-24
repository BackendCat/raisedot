# Changelog

## 0.2.0

Programs written for 0.1 build and print the same.

- Shapes on a `Canvas`: `polyline`, `polygon`, `rectangle`, `circle` and `ellipse`; `fill_polygon`, `fill_rectangle`, `fill_circle` and `fill_ellipse`; `quadratic` and `cubic`.
- `Canvas::symbol(column, row)`, and `topmost(&canvases, column, row)` for clicks.
- `Frame`: cells with a character and two colours. `draw` lays canvases over it, `write` puts text into it.
- `Picture`: pixels with colours, from bytes or from a rule for each pixel, shown as `Frame::blocks`, `Frame::dots` or `Frame::ascii`.
- `Frame::render` and `Frame::text`: a frame for printing, with its colours or without.
- `Screen::show`: only the cells that changed, proved to leave the terminal with the new frame. `Screen::forget`: the next one is whole.
- `Canvas::push_row` adds nothing for a row that is not there. The proofs of a caller still show that the row exists.
- A second crate, `@raisedot//solid`: triangle models, a camera and light, as a `Picture` or as lines. It is proved safe in memory only.
- A third crate, `@raisedot//pixels`: pictures in true pixels, for terminals that know kitty's images.
- New examples `clock`, `evening`, `looks`, `moving` and `shader`, and a page on the architecture.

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
