# raisedot: calls, clauses and names for proofs

Every public call of the crate `raisedot` with its types and its clauses, the names of the specification, and the lemmas for
callers. The crates beside it, `solid` and `pixels`, are described in their own `src/lib.rt`.
The clauses are the ones in `src/`; the definitions they use are in `specs/`.

## Set up a project that proves its own functions

`MODULE.bazel` and `BUILD.bazel` are in the [README](../README.md#install). Put these four lines in `proofs/Lib.antt`
of your project. They turn on Rattle's default tactic, which tries every goal of your code:

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

Without that file, the build stops with ``error: `framed` has goals that proofs/ doesn't answer``, then lists each goal, for
example `goal push_row-requires` or `goal overflow_sub-height`. The message ends with "put this line in proofs/Lib.antt",
the last line of the file above; the other three are the file's head. A program that has no goal builds without the file.

## Prove your own function

[`examples/prove`](../examples/prove) is a program with two functions of this kind, built and run in the checks:

```rust
//! Two functions with clauses of their own, proved against the canvas's specification.

#![targets("x86_64-linux")]

use raisedot::Canvas;

ghost { from Rattle.raisedot.specs use lit_at, on_canvas };

/// Lights the top left dot, and says so in the terms of the specification.
fn mark_corner(canvas: &mut Canvas)
    requires { on_canvas canvas.old 0 0 ≡ true }
    ensures { lit_at canvas.new (pos 0) (pos 0) ≡ true }
{
    canvas.set(0, 0);
}

/// Shows and hides a cursor: the picture is as it was.
fn blink(canvas: &mut Canvas, x: i32, y: i32)
    ensures { canvas.new ≡ canvas.old }
{
    canvas.toggle(x, y);
    canvas.toggle(x, y);
}

#[unconfined]
fn main() {
    let mut canvas = Canvas::new(1, 1);
    mark_corner(&mut canvas);
    blink(&mut canvas, 1, 3);
    print!("{}", canvas.render());
}
```

Its output:

```text
⠁
```

- `canvas.old` and `canvas.new` are the canvas before and after a call that takes `&mut Canvas`. `canvas.now` is the canvas
  of a `&Canvas`. Each is a `specs.Image` in the clauses.
- Name a definition of the specification with `from Rattle.raisedot.specs use ...` inside `ghost { }`. Messages print it as
  `specs.lit_at`, but in your crate `specs` is your own module: `specs.lit_at` there fails with "module
  `Rattle.<your crate>.specs` has no `lit_at` that can be named from here".
- Dots in clauses are `ℤ`, and a bare `0` is refused: write `pos 0`. A `u8` or `u16` value converts by itself, as in
  `lit_at canvas.new (pos x) (pos y)` with `x: u8`.
- `lit_at canvas x y` is true when the dot is lit and on the canvas. `on_canvas canvas x y` (with `x`, `y` natural numbers)
  says that the dot is on it. Both are `Bool`, so a clause compares with `≡ true` or `≡ false`.

## Canvas: dots

`Canvas` has a derived `Drop` and nothing else: no `Clone`, no `PartialEq`, no `Debug`, no `Display`. Use `render()` for text.

| Call | Types | Clauses |
|---|---|---|
| `Canvas::new(columns, rows)` | `(u16, u16) -> Canvas` | `result ≡ specs.blank columns rows`. Aborts if the heap cannot hold `columns * rows` bytes |
| `columns()` | `&self -> u16` | `result ≡ self.now.columns` |
| `rows()` | `&self -> u16` | `result ≡ self.now.rows` |
| `width()` | `&self -> i32` | `result ≡ pos (2 * self.now.columns)` |
| `height()` | `&self -> i32` | `result ≡ pos (4 * self.now.rows)` |
| `is_set(x, y)` | `(&self, i32, i32) -> bool` | `result ≡ specs.lit_at self.now x y` |
| `set(x, y)` | `(&mut self, i32, i32)` | `specs.Draws (specs.dot x y) self.old self.new` |
| `unset(x, y)` | `(&mut self, i32, i32)` | `specs.Erases (specs.dot x y) self.old self.new` |
| `toggle(x, y)` | `(&mut self, i32, i32)` | `specs.Flips (specs.dot x y) self.old self.new` |
| `clear()` | `&mut self` | `self.new ≡ specs.blank self.old.columns self.old.rows` |
| `merge(&other)` | `(&mut self, &Canvas)` | `specs.Draws (specs.lit_at other.now) self.old self.new` |
| `line(start, end)` | `(&mut self, (i32, i32), (i32, i32))` | `specs.Draws (specs.segment start end) self.old self.new` |
| `polyline(&points)` | `(&mut self, &[(i32, i32)])` | `specs.Draws (path points.now) self.old self.new`: the segments from each point to the next; one point is one dot |
| `polygon(&points)` | the same | `Draws (ring points.now)`: also the segment from the last point to the first |
| `fill_polygon(&points)` | the same | `Draws (area points.now)`: the ring, and each dot with an odd number of sides to its left |
| `rectangle(corner, opposite)` | `(&mut self, (i32, i32), (i32, i32))` | `Draws (outline (box corner opposite))`; the corners in any order, both included |
| `fill_rectangle(corner, opposite)` | the same | `Draws (box corner opposite)` |
| `ellipse(centre, radii)` | the same | `Draws (outline (oval centre radii))` |
| `fill_ellipse(centre, radii)` | the same | `Draws (oval centre radii)`: the dots nearer than the radii and half a dot; none if a radius is negative |
| `circle(centre, radius)`, `fill_circle(..)` | `(&mut self, (i32, i32), i32)` | the ellipse with two equal radii |
| `quadratic(start, control, end)` | `(&mut self, (i32, i32), ..)` | `DrawsCurve (raised ..) (raised ..)`: segments through points of the exact curve, each rounded to its dot |
| `cubic(start, first, second, end)` | the same | `DrawsCurve (tripled ..) (tripled ..)`, likewise |
| `dither(&picture)` | `(&mut self, &Picture)` | `Draws (shade picture.now)`: a dot where the light of the pixel passes the level of its place |
| `symbol(column, row)` | `(&self, u16, u16) -> char` | `result ≡ symbol_at self.now column row`: U+2800, no dots, off the canvas |
| `push_row(row, &mut text)` | `(&self, u16, &mut String)` | `requires row < self.now.rows`, and adds nothing for another row in a build without proofs; `text.new ≡ text.old ++ specs.row_text self.now row` |
| `render()` | `&self -> String` | `result ≡ specs.text self.now`; `length result ≡ self.now.rows * (3 * self.now.columns + 1)` |

`Draws`, `Erases` and `Flips` say that the size is the same and that, for every dot `(x, y)` of the canvas, the dot is added,
cleared or flipped when the shape holds it, and is as it was otherwise. A shape is a function from two `ℤ` to `Bool`.
Only `new`, `push_row` and `render` allocate; the proofs check it. Every call returns and none panics, as long as
`push_row` gets a row that exists.

`specs/Shapes.antt` has the shapes. `outline shape` is one definition for rectangles, circles and ellipses: the dots of a shape that have a neighbour outside
it, to the left, right, above or below. So an outline has no dot that its filled shape lacks.

`topmost(layers: &[Canvas], column: u16, row: u16) -> Option<usize>` has the clause `IsTopmost layers.now column row result`:
the layer found has a dot in that cell, and no later one has. `None` means that none has.

## Picture: a colour for each pixel

`Rgb { red, green, blue }` is three `u8`; `Rgb::new(red, green, blue)`, `Rgb::BLACK` and `Rgb::WHITE`. The definitions are in
`specs/Frames.antt`.

| Call | Types | Clauses |
|---|---|---|
| `Picture::new(width, height, colour)` | `(u16, u16, Rgb) -> Picture` | `result ≡ even width height colour` |
| `Picture::from_fn(width, height, colour)` | `(u16, u16, Fn(u16, u16) -> Rgb) -> Picture` | `requires` that `colour` can be called for each pixel; `IsRuled F-Fn.post colour width height result`: each pixel is what `colour` gives for it |
| `Picture::from_rgba(width, height, &bytes, behind)` | `(u16, u16, &[u8], Rgb) -> Option<Picture>` | none, tested. Four bytes for a pixel, row by row; what is transparent shows `behind`. `None` if there are fewer than `4 * width * height` bytes |
| `width()`, `height()` | `&self -> i32` | the size |
| `at(x, y)` | `(&self, i32, i32) -> Rgb` | `result ≡ pixel_at self.now x y`: black outside |
| `put(x, y, colour)` | `(&mut self, i32, i32, Rgb)` | `Paints x y colour self.old self.new` |
| `cropped(left, top, width, height)` | `(&self, i32, i32, u16, u16) -> Picture` | `IsCropped self.now left top width height result` |
| `scaled(width, height)` | `(&self, u16, u16) -> Picture` | the size only. A pixel is the average light of what it covers, where a pixel covered in part counts for that part |
| `fitted(width, height)` | the same | none, tested. The largest size of the same shape within these, where a side has one pixel at least. Empty if one of the four sides is 0 |

## Frame: what the terminal should show

`Cell { symbol: char, ink: Option<Rgb>, paper: Option<Rgb> }`; `None` is the terminal's own colour, and `Cell::EMPTY` is a space.
A symbol has to be one column wide.

| Call | Types | Clauses |
|---|---|---|
| `Frame::new(columns, rows)` | `(u16, u16) -> Frame` | `result ≡ bare columns rows` |
| `columns()`, `rows()` | `&self -> u16` | the size |
| `at(column, row)` | `(&self, u16, u16) -> Cell` | `result ≡ looks (cell_at self.now column row)`: as a terminal shows it. A control character is U+FFFD, and a space has no ink. Empty outside |
| `put(column, row, cell)` | `(&mut self, u16, u16, Cell)` | `Puts column row cell self.old self.new` |
| `write(column, row, text, ink)` | `(&mut self, u16, u16, &str, Option<Rgb>)` | `Writes column row symbols ink self.old self.new`, where `text.now ≡ encode_all symbols`: the paper stays |
| `draw(&canvas, ink)` | `(&mut self, &Canvas, Option<Rgb>)` | `Lays canvas.now ink self.old self.new`: new dots join the ones that are there; cells without a new dot stay |
| `tint(&picture)` | `(&mut self, &Picture)` | `Tints self.old self.new`: only inks change. Which colour they get is tested |
| `paste(column, row, &other)` | `(&mut self, u16, u16, &Frame)` | `Pastes column row other.now self.old self.new` |
| `Frame::blocks(&picture)`, `Frame::dots(&picture)`, `Frame::ascii(&picture, ramp)` | `-> Frame` | the size only: `(width + 1) / 2` by `(height + 3) / 4` cells. The look is tested. `ASCII_RAMP` is a ramp to begin with |
| `render()` | `&self -> String` | none, tested. Colours as escape sequences, plain colours and a line break after each row |
| `text()` | `&self -> String` | none, tested. The same without colours |

## Screen: only what changed

| Call | Types | Clauses |
|---|---|---|
| `Screen::new()` | `-> Screen` | `result ≡ None`: nothing is known of the terminal |
| `show(next)` | `(&mut self, Frame) -> String` | `Brings self.old self.new next result` |
| `forget()` | `&mut self` | `self.new ≡ None`: nothing is known any more, and the next frame is sent whole |

`Brings` is in `specs/Terminal.antt`: `self.new` is the new frame, and the text takes every terminal that has room for the frame
to one that shows it. If `self.old` is a frame of the same size, the terminal has to show that one before.

A `Screen` owns the whole display. A frame that is sent whole starts by clearing all of it, also outside the frame, and even an
empty one does. The text ends with plain colours. It is held together by synchronized output (mode 2026), which it turns on and
off again, and it sets no other mode: entering another screen and hiding the cursor are up to you. A program that draws in a part
of the display, such as a widget in a TUI, takes the cells from the `Frame` with `at` and needs no `Screen`.

## Lemmas for callers

`from Rattle.raisedot.specs.Lemmas.Drawing use ...` in the `proofs/Lib.antt` of your project, and put the names in a rule set
next to `auto`:

```antt
from Rattle.core.specs.Lemmas.Auto use auto
from Rattle.raisedot.specs.Lemmas.Drawing use flip_back

pub ruleset default_tactic = (auto, flip_back)
```

`auto` alone proves `blink` above and the claim that two lines drawn in either order give the same picture. Add a lemma
when a goal stays open.

| Module | Names |
|---|---|
| `Lemmas.Drawing` | `draws_commute`, `draws_again`, `drawn_off_canvas`, `line_off_canvas`, `merge_draws`, `merge_joins`, `flip_back` |
| `Lemmas.Lines` | `near_line`, `near_line_down`, `no_gap_line`, `no_gap_line_down`, `has_ends`, `none_past_ends`, `one_per_step`, `some_per_step`, `either_way` |
| `Lemmas.Text` | `text_length`, `text_shows_all`, `dot_in_text`, `symbol_is_dots` |

`unset` and `toggle` do not commute with drawing, and no lemma says they do.

## Mistakes that the compiler reports

- `expected u16, found usize` for `Canvas::new(values.len(), 4)`. Write `values.len() as u16`; the cast is a goal, so a
  `requires { length values.now < 1000 }` or similar has to bound the length.
- `goal push_row-requires`: the row is not known to be on the canvas. Loop over `0..canvas.rows()`, and have the four
  lines of `proofs/Lib.antt` above.
- `` the numeral `0` is checked against `ℤ` ``: write `pos 0`.
- `` `Canvas` doesn't implement `Display` ``: print `canvas.render()`.
