# Verification

What is proved about raisedot, what the proofs rest on, and how to run every check again.

## Theorems

Each item names what backs it. The statements are in `specs/` (the definitions), `lemmas/` (theorems about them) and
in the clauses (`requires`, `ensures`) of the functions in `src/`. The proved build checks the code against the clauses.

- Every call returns, and none panics. The crate is marked `#![total]`, so the proved build shows for each function that
  it ends and does not panic, wherever its `requires` holds. Running out of memory or stack still aborts the program.
- A line has exactly the dots of `segment`. `line` has the clause `Draws (segment start end)`, for ends anywhere in `i32`.
- A line is straight and has no gaps. `near_line` and `near_line_down`: each dot is within half a dot of the true line.
  `no_gap_line` and `no_gap_line_down`: neighbouring steps differ by at most one dot. `one_per_step` and `some_per_step`:
  a step along the long side never has two dots, and has one (the `_down` forms are the steep case). `has_ends`: both ends
  are in. `none_past_ends`: nothing beyond them. `either_way`: the same dots whichever end comes first.
- The text shows exactly the dots, and the dots can be read back. `render` has the clause `result ≡ specs.text self.now`.
  `text_shows_all`: two pictures of one size with the same text have the same dots on the canvas. `dot_in_text`: `read_dot`, a
  decoder written in `specs/Lib.antt`, gives back every dot of the canvas from its text. `symbol_is_dots` ties each
  character to its dots, and `text_length` fixes the length.
- One dot, and nothing else. `set`, `unset` and `toggle` have the clauses `Draws`, `Erases` and `Flips` of one `dot`:
  every other dot of the picture, and its size, stay as they were. `flip_back`: `toggle` twice is the identity.
- Off the canvas is dark. `is_set` has the clause `result ≡ specs.lit_at self.now x y`, and `lit_at` is false off the
  canvas. `stray_light_is_not_seen` and `erasing_off_the_canvas_does_nothing` show it on a picture that is lit everywhere.
  A dot or a line off the canvas changes nothing (`drawn_off_canvas`, `line_off_canvas`), and cutting a line at the edge
  moves no dot: the clause adds the dots of `segment` that are on the canvas and no others.
- Every other shape has exactly the dots of its definition in `specs/Shapes.antt`: `box` and `oval` by one inequality each,
  `path` and `ring` by the segments of `line`, `area` by the ring and the odd number of sides to the left, and `outline` once
  for `box` and `oval`. The code works row by row and is much faster than the definitions; the proofs join the two.
- A curve is a row of segments through points of the exact curve, each rounded to the nearest dot, a half upwards. How many
  segments there are follows from how far the controls bend. The rule is chosen so that a segment strays from the true curve by
  a quarter of a dot at most in `x` and a quarter in `y`, before rounding; that bound is a known estimate for such curves, and
  has no proof here.
- One pixel, one cell, and nothing else. `Picture::put`, `Frame::put`, `write`, `draw` and `paste` say which cells change, what
  they become, and that the others stay. `cropped` says where each pixel comes from.
- Pixels that others keep are read inside their bytes. That every byte of every pixel is there (`HasPixels`) is an invariant of `RawPixels`: the two
  calls that make one have the clause `IsView`, which gives `None` just if it does not hold, for all lengths and sizes, and every index in the code is a
  goal of its own. `RawPixels::fitted` and `Picture::fitted` have the size `fitted_size`, and `fitted_fits` shows that it is within the one asked for.
- A text from `one_column` has only characters of its table. Its clause says what becomes of each character; `all_one_column`: all of the result
  are in the table. `one_column_stays`: a text that had only those is unchanged. `one_column_commands_nothing`: no control character is among them.
- `topmost` finds the last canvas with a dot in the cell.
- A difference is as good as a whole frame. `Screen::show` has the clause `Brings`: its text is a list of commands, and obeying
  them takes every terminal that has room to one that shows the next frame. If the frame before had the same size, the terminal
  has to show it still, with plain colours set. The first frame, a frame of another size and the frame after `forget` need nothing known before.
  Every character of a cell goes to a place with room for it, and none of them is a control character; the only escape sequences in
  the text are the commands of `Screen` itself. If no cell looks different, the text is empty (`quiet`), and it never has more than 40 bytes
  and 60 for each cell (`short`). That a single unchanged cell costs nothing is tested. What the terminal shows outside the frame is no part of the
  promise, nor that it shows all changes at once.
- A printed frame shows its cells. `Frame::render` has the clause `ArePrinted`: each row is a list of the same commands, which obeyed from the start of a
  row, with no colours set, put the row's cells there, change no other cell and leave no colours set. `Frame::text` has the symbols alone (`lines`).
- Merging is drawing. `merge` has the clause `Draws (specs.lit_at other.now)`, for canvases of any two sizes: each dot of
  the other canvas that falls on this one is added at its own `(x, y)`. For canvases of one size, `merge_draws`: merging a
  picture of a shape is drawing the shape, and `merge_joins`: merging two pictures gives the picture of both shapes.
- Drawing commutes and repeats. `draws_commute`: drawing two shapes in either order gives the same picture.
  `draws_again`: drawing a shape twice is drawing it once.
- Drawing allocates nothing. `specs/Allows.antt` says what each function may do besides computing, and the proved build
  checks each function against it. Its first entry, `("", no_more)`, holds for every function that has no entry of its own,
  so a new function that allocates is refused until it gets one. (Rattle's table passes over `async` functions, those with an
  IO contract and a few other kinds; there are none here.) Of the canvas, only `new`, `push_row` and `render` have an entry for allocating. The modules `screen` and `columns` have one entry each for all of it, since most of their functions add to a text; a new function there is allowed to allocate without being named.
  The end of a canvas has the narrowest limit that Rattle has for freeing; it also covers allocating without an abort, which
  the derived `Drop` does not do. Two of the planted bugs, a temporary `Vec` in `line` and one in a new function without an entry,
  are refused at exactly this check.

`unset` and `toggle` do not commute with drawing: `draw_then_unset` and `unset_then_draw` give two different pictures from
the same two calls, and `draw_then_toggle` and `toggle_then_draw` likewise. So the theorems on order are about drawing only.

## What the proofs rest on

To know what is proved, read `specs/Lib.antt`, `specs/Shapes.antt`, `specs/Frames.antt`, `specs/Terminal.antt`, `specs/Columns.antt`,
`specs/Allows.antt` and the clauses in `src/`. These are trusted, and so is the compiler. They rest on `encode_all`, the UTF-8 of Rattle's `core`; Rattle's integers; AnTT with its native numbers. The weight
of each dot in a character is tied to Unicode by `tools/check-braille-names.py` and by ratatui's table (`tests/oracle`), and
not by a proof.

The compiler's front end (reading, typing, code generation) is not verified: the proofs are about Rattle's own reading of the
code. `tools/plain-rust.sh` runs the code as plain Rust, so it says nothing about that front end. The proofs hold for x86-64
Linux and for a proved build.

`specs/Terminal.antt` is a model: it says what a terminal does with each of the eight commands that a `Screen` sends. No code
stands behind it. `tests/terminal.py` compares it with one terminal, tmux. Compare it with the documents of yours. This is what it assumes:

- The whole text arrives, and in order.
- Every character is one column wide. `show` places the cursor anew after one that may not be, which keeps the harm small and which only `tests/terminal.py` checks. `write` does not check it; `one_column` is for texts that you do not know. A terminal set to East Asian
  widths breaks this for the block characters, and for Greek and Cyrillic letters.
- A new character takes the place of the old one, places are counted from the top left corner of the whole window, and
  colours of 24 bits are understood. This is how every terminal starts. A program that changed it, by insert mode or a
  scrolling region, has to change it back first.
- Between two frames of one size, nothing else changes what the terminal shows. Otherwise call `forget`.

`Screen::ENTER` and `Screen::LEAVE` are not among the eight commands. They need no place in the model: `ENTER` comes before a first frame,
which is proved from any state of a terminal that has room for it, and `LEAVE` comes after the last. That a terminal has an alternate screen is assumed.

Two things have no promised effect in the model, since terminals differ there: a command that leaves the terminal, and one more
character after the last column. The proof shows that `show` sends neither.

These calls have no clause, or one about the size only. They are proved to return and not to panic, and tested otherwise:

- `Frame::blocks`, `dots` and `ascii`: how close the look is to the picture;
- the colours of `Picture::scaled`, `Picture::fitted`, `RawPixels::fitted` and `tint`: averages of light, all computed by one function, `average` in
  `src/light.rt`. The tests compare it with the definition, pixel by pixel, and `RawPixels::fitted` with the way through a whole picture. One planted
  bug reads rows without their gaps: that stays inside the bytes, so the proofs accept it, and the tests do not;
- `Picture::from_rgba`.

The crate `solid` is proved safe in memory and nothing more: it may panic, and its geometry is tested. The crate `pixels` is
proved to return and not to panic, and its text is tested.

These are outside the proofs:

- How a font draws the characters. A terminal may show the dots large, small, or joined.
- The time that a call takes.
- Running out of memory. `new`, `render` and `push_row` then abort, as Rust's `Vec` does.

## A caller with a goal of its own

Two calls have a precondition. `Picture::from_fn` requires that its closure can be called for each pixel; a closure that needs nothing
more than its ranges, as most, leaves no goal. `push_row(row, text)` requires `row < rows()`. It adds one row of cells without a
line break, for a program that puts the rows in place itself. In a program built without proofs, a row that is not there adds
nothing. A proved caller has to show that the row exists, and a loop
over `0..canvas.rows()` shows it, once the default tactic is on (below). This is `examples/framed/src/main.rt`:

```rattle
//! Puts a frame around a picture, row by row. `#[unconfined]` allows printing.

#![targets("x86_64-linux")]

use raisedot::Canvas;

fn framed(canvas: &Canvas) -> String {
    let mut text = String::new();
    // `push_row` requires `row < canvas.rows()`. The loop's range shows it to the default tactic that
    // `proofs/Lib.antt` turns on; without that file the build stops at `push_row-requires`.
    for row in 0..canvas.rows() {
        text.push_str("| ");
        canvas.push_row(row, &mut text);
        text.push_str(" |\n");
    }
    text
}

#[unconfined]
fn main() {
    let mut canvas = Canvas::new(8, 2);
    canvas.line((0, canvas.height() - 1), (canvas.width() - 1, 0));
    print!("{}", framed(&canvas));
}
```

Your own arithmetic is a goal as well: `canvas.height() - 1` must be shown not to overflow. Rattle's default tactic proves all
goals of this program, and `examples/framed/proofs/Lib.antt` turns it on:

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

With `0..canvas.rows().max(1)` as the loop's range, the build stops at the goal `push_row-requires`. The program prints:

```text
| ⠀⠀⠀⠀⣀⠤⠒⠉ |
| ⣀⠤⠒⠉⠀⠀⠀⠀ |
```

## Tools

A Rattle compiler is needed. It has to be built from source; this repository does not ship one.

- Rattle at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`, with its compiler built at `rattle/build/rattle`. Follow
  Rattle's own README to build it. The build took 3 h 15 min on a machine with 8 vCPUs and gave a compiler with sha256
  `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`.
- Bazel through Bazelisk (`.bazelversion` pins 9.3.1).
- For a proved build, up to 14 GiB of memory and about 7 GB of disk. The first one also proves Rattle's library: the commands
  below took 4 min on a machine with 16 hardware threads and 30 GiB of memory. Each Bazel workspace that proves the library
  keeps its own 7 GB; `bazel clean` frees them.

`MODULE.bazel` takes Rattle from `.cache/upstream/rattle`, a path that is not in the repository. Provide it with a link to
your checkout of Rattle (the folder that has `rattle/` and `antt/`), or edit its `local_path_override` to your path:

```sh
mkdir -p .cache && ln -s /path/to/your/rattle-checkout .cache/upstream
bazel build //:raisedot //tests/app //examples/hello
bazel-bin/examples/hello/hello
```

`.bazelrc` also reads `.cache/upstream/rattle/user.bazelrc` if it is there, for your own Bazel options.

`tools/unproved.sh` is a quick build of `tests/app` and the demo without proofs, with the compiler named by
`RATTLE_COMPILER` (default: `.cache/upstream/rattle/build/rattle`). It reads the interfaces (`.rti` files) of Rattle's library,
which this command in `.cache/upstream/rattle` writes:

```sh
bazel build --output_groups=code //library/{core,os,access,heap,global,alloc,std}
```

## Running the checks

`tools/check-all.sh` runs these steps, in order and with one line for each, and skips what your machine cannot run. A run with
skipped steps says so in its last line and exits with 3, unless `--allow-skips` is given; a failed step makes it 1.

| Step | What it runs | Needs |
|---|---|---|
| `docs` | the documents show the examples as they are, and the picture in the README is what `examples/evening` prints | `python3` |
| `rules` | scan BUILD.bazel for unproved, axioms or literal `proved = False` outside `tests/plain` | `grep` |
| `antt` | AnTT accepts the definitions and lemmas about the canvas, with no hole and no axiom (`tools/check-antt.sh`). `Allows`, `Terminal`, `Columns`, and the proofs that need types from the code are left out here, and checked by `proved` | AnTT's checker (see below) |
| `plain` | the code with its clauses stripped, run as plain Rust: `tests/model`, ratatui's lines, 20,000 cropped lines, the shapes, pictures, frames and streams, the demo; the 256 Braille names; the table of `one_column` against Unicode's data (`tools/check-columns.py`); `tests/oracle`, whose output is `tests/plain/src/expected.txt` | `cargo`, `python3` |
| `terminal` | `tests/terminal.py`: 400 random frames in tmux, read back with their colours; 200 after others with symbols of other widths; a frame cut after each of its bytes, and then `LEAVE`. tmux runs with a server of its own | `tmux`, `cargo`, `python3` |
| `ratatui` | the library's lines and symbols against ratatui's own functions (`tools/compare-with-ratatui.sh`) | `cargo`, `python3`, `curl`, network |
| `proved` | the proved build of the library, `solid`, `pixels`, `tests/app` (a small proved program), `tests/demo` and the examples; `bazel test //tests/... //solid/... //pixels/...`, which runs `tests/model` (proved), `tests/plain` (run only) and the tests of `solid` and `pixels` on the Rattle build; `tests/stream`, which cuts, stops and stalls `examples/stream` | the compiler, Bazel, `python3` |
| `refused` | 32 planted bugs in `tests/refused` are refused by the proved build where `expected.txt` says; three more build, and the test that `expected.txt` names fails | the compiler, Bazel |

Environment variables, all optional: `ANTT_CHECK` (the command that checks an AnTT folder; the default is `antt check` built in
`.cache/upstream/antt/target/release/`), `BAZEL` (the Bazel command) and `RATTLE_WORKSPACE` (another Bazel workspace that depends on
this repository as the module `raisedot`; proved builds then run there). Steps by name: `tools/check-all.sh antt plain`.

AnTT's checker is part of the Rattle checkout: run `cargo build --release -p antt` in `.cache/upstream/antt`. That takes about
15 minutes, and its README says what else it needs.

The `refused` step builds patched copies of this repository. Without `RATTLE_WORKSPACE`, the copy in `.scratch/refused` is a Bazel
workspace of its own, which proves Rattle's library a second time and keeps another 7 GB. To have one tree for everything, make a
folder with this `MODULE.bazel` and copies of `.bazelversion` and `.bazelrc`, and name it in `RATTLE_WORKSPACE`:

```python
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/path/to/rattle/rattle")
bazel_dep(name = "raisedot")
local_path_override(module_name = "raisedot", path = "/path/to/raisedot")
```

## Comparison with ratatui

- `tests/plain` draws every line between two dots of a 3x2-cell canvas (2,304 lines) with the Rattle build and compares each
  picture with `tests/plain/src/expected.txt`.
- `tests/oracle` wrote that file. It transcribes ratatui's `for_each_line_point` functions, in
  `ratatui-widgets/src/canvas/line.rs` at commit `ad88481b0707067b4b245b9a2a784410608bbc4b` (MIT), and compares ratatui's
  table of 256 characters with the symbols here.
- `tools/compare-with-ratatui.sh` compares the library with the original functions: it downloads the two source files at
  that commit, stops if a hash differs, and runs both on every line of a 14x14 grid and on 20,000 random lines up to 120 dots long.
- These functions take ends that are on the grid. ratatui's `Line` shape first clips a line to the canvas in floating point, so
  the dots of a line that leaves the canvas can differ from the ones here.
- A line that leaves the canvas has the dots of the same line on a larger canvas, cut at the edge (`tests/plain/src/cropping.rs`).

## Planted bugs

The proved build accepts the library and a program that uses it. The `refused` patches show that wrong code does not pass.
Most change a line or a few of the code, one changes only the definitions, and two change both. The build stops at an open
goal, at a lemma, or at a hand-written answer in `proofs/` that no longer fits the code, as `tests/refused/expected.txt` says for
each.

An answer that does not fit shows only that this one proof fails. So `lemmas/Examples.antt` proves for those patches that the
clause itself is false for the wrong result: `setting_keeps_the_other_dots`, `unsetting_clears_its_dot`,
`toggling_clears_a_lit_dot` and `merging_keeps_a_dot_of_both`. Three more lemmas there do the same for a `clear` that leaves a dot,
an `unset` that misses a far dot, and an `is_set` that finds a dot at the last `i32`.

One patch rounds halves up in the code and in the definition together (`drift_rounds_halves_up_in_code_and_spec`). The proofs
cannot see that, since code and definition agree. Only the tests that run the code do: the model in `tests/model`, which
states the rule for halves itself, and the comparison with ratatui.

## Layout

`src/` the code. `specs/` the definitions and the limits of each function. `lemmas/` the theorems about the definitions.
`proofs/` the answers that the proved build needs. `tests/` a proved program that uses every kind of call, the demo, the model
tests, the frames in a real terminal, the comparison with ratatui and the planted bugs. `examples/` programs that the README and this file quote.
`tools/` the scripts. `docs/architecture/` how the parts fit together.

