# raisedot

A canvas of dots for terminal programs written in Rattle: eight dots to a character cell, printed as Braille patterns.
Its code is proved against a specification written in AnTT. A line with both ends on the canvas has the same dots as
ratatui's line function gives; that is tested, not proved.

```text
⠑⢄⠀⠀⠀⠀⡠⠊
⠀⠀⠑⢄⡠⠊⠀⠀
⠀⠀⡠⠊⠑⢄⠀⠀
⡠⠊⠀⠀⠀⠀⠑⢄
```

This is the output of `examples/hello`, listed below.

## Use

`examples/hello/src/main.rt` is built with the library, so this listing is checked by `tools/check-all.sh`:

```rattle
//! Draws two crossing lines on a small canvas and prints it. `#[unconfined]` allows printing and, with it, the proofs say only
//! that the program is safe.

#![targets("x86_64-linux")]

use raisedot::Canvas;

#[unconfined]
fn main() {
    let mut canvas = Canvas::new(8, 4);
    canvas.line((0, 15), (15, 0));
    canvas.line((0, 0), (15, 15));
    print!("{}", canvas.render());
}
```

To use the library in your own Bazel project, you need the tools listed under "Build and try", a clone of this repository and a
checkout of Rattle. Nothing is published in a registry, so `MODULE.bazel` names both folders:

```python
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/path/to/your/rattle-checkout/rattle")
bazel_dep(name = "raisedot")
local_path_override(module_name = "raisedot", path = "/path/to/raisedot")
```

`BUILD.bazel` depends on the library, and `src/main.rt` can be the program above:

```python
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "program",
    deps = [
        "@raisedot//:raisedot",
        "@rattle//library/std",
    ],
)
```

Copy `.bazelversion` and `.bazelrc` from this repository too. `bazel build //:program` then proves your program and compiles it.

Sizes are in character cells (a cell is 2 dots wide and 4 high), the dot (0, 0) is at the top left, and `y` grows down.
The calls are `new`, `columns`, `rows`, `width`, `height`, `set`, `unset`, `toggle`, `is_set`, `line`, `clear`, `merge`,
`render` and `push_row`; the doc comment of each says what it does. Only x86-64 Linux is a target.

One call has a precondition: `push_row(row, text)` requires `row < rows()`. It adds one row of cells without a
line break, for a program that puts the rows in place itself. A proved caller has to show that the row exists, and a loop
over `0..canvas.rows()` shows it. This is `examples/framed/src/main.rt`:

```rattle
//! Puts a frame around a picture, row by row. `#[unconfined]` allows printing.

#![targets("x86_64-linux")]

use raisedot::Canvas;

fn framed(canvas: &Canvas) -> String {
    let mut text = String::new();
    // `push_row` requires `row < canvas.rows()`, and the loop's range shows it.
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

## What is proved

Each item names what backs it. The statements are in `specs/Lib.antt` (the definitions), `lemmas/` (theorems about them) and
in the clauses (`requires`, `ensures`) of the functions in `src/`. The proved build checks the code against the clauses.

- **Every call returns, and none panics.** The crate is marked `#![total]`, so the proved build shows for each function that
  it ends and does not panic, wherever its `requires` holds. Running out of memory or stack still aborts the program.
- **A line has exactly the dots of `segment`.** `line` has the clause `Draws (segment start end)`, for ends anywhere in `i32`.
- **A line is straight and has no gaps.** `near_line` and `near_line_down`: each dot is within half a dot of the true line.
  `no_gap_line` and `no_gap_line_down`: neighbouring steps differ by at most one dot. `one_per_step` and `some_per_step`:
  a step along the long side never has two dots, and has one (the `_down` forms are the steep case). `has_ends`: both ends
  are in. `none_past_ends`: nothing beyond them. `either_way`: the same dots whichever end comes first.
- **The text shows exactly the dots, and the dots can be read back.** `render` has the clause `result ≡ specs.text self.now`.
  `text_shows_all`: two pictures of one size with the same text have the same dots on the canvas. `dot_in_text`: `read_dot`, a
  decoder written in `specs/Lib.antt`, gives back every dot of the canvas from its text. `symbol_is_dots` ties each
  character to its dots, and `text_length` fixes the length.
- **One dot, and nothing else.** `set`, `unset` and `toggle` have the clauses `Draws`, `Erases` and `Flips` of one `dot`:
  every other dot of the picture, and its size, stay as they were. `flip_back`: `toggle` twice is the identity.
- **Off the canvas is dark.** `is_set` has the clause `result ≡ specs.lit_at self.now x y`, and `lit_at` is false off the
  canvas. `stray_light_is_not_seen` and `erasing_off_the_canvas_does_nothing` show it on a picture that is lit everywhere.
  A dot or a line off the canvas changes nothing (`drawn_off_canvas`, `line_off_canvas`), and cutting a line at the edge
  moves no dot: the clause adds the dots of `segment` that are on the canvas and no others.
- **Merging is drawing.** `merge` has the clause `Draws (specs.lit_at other.now)`, for canvases of any two sizes: each dot of
  the other canvas that falls on this one is added at its own `(x, y)`. For canvases of one size, `merge_draws`: merging a
  picture of a shape is drawing the shape, and `merge_joins`: merging two pictures gives the picture of both shapes.
- **Drawing commutes and repeats.** `draws_commute`: drawing two shapes in either order gives the same picture.
  `draws_again`: drawing a shape twice is drawing it once.
- **Drawing allocates nothing.** `specs/Allows.antt` says what each function may do besides computing, and the proved build
  checks each function against it. Its first entry, `("", no_more)`, holds for every function that has no entry of its own,
  so a new function that allocates is refused until it gets one. (Rattle's table passes over `async` functions, those with an
  IO contract and a few other kinds; there are none here.) Only `new`, `push_row` and `render` have an entry for allocating.
  The end of a canvas has the narrowest limit that Rattle has for freeing; it also covers allocating without an abort, which
  the derived `Drop` does not do. Two of the planted bugs, a temporary `Vec` in `line` and one in a new function without an entry,
  are refused at exactly this check.

`unset` and `toggle` do not commute with drawing: `draw_then_unset` and `unset_then_draw` give two different pictures from
the same two calls, and `draw_then_toggle` and `toggle_then_draw` likewise. That is why the promise above is about drawing only.

What a reader has to read and trust, besides the compiler: `specs/Lib.antt`, `specs/Allows.antt` and the clauses in `src/`.
What they rest on: `encode_all`, the UTF-8 of Rattle's `core`; Rattle's integers; AnTT with its native numbers. The weight of
each dot in a character is tied to Unicode by `tools/check-braille-names.py` and by ratatui's table (`tests/oracle`), and not
by a proof.

## What is not promised

- How a font draws the characters. A terminal may show the dots large, small, or joined.
- Speed. Nothing here bounds the time of any call.
- That `new`, `render` or `push_row` succeeds when memory runs out: they abort, as Rust's `Vec` does.
- Any protection for an unproved caller that breaks the `requires` of `push_row`. Nothing checks the row at run time: in a
  program built without proofs, `push_row(1, ..)` on a canvas of one row printed two cells of other memory.
- That the compiler's front end (reading, typing, code generation) is right. The proofs are about Rattle's own reading of
  the code, and the tests that run the code as plain Rust (`tools/plain-rust.sh`) say nothing about that.
- That `unset` and `toggle` commute with drawing; they do not (see above).
- Anything outside x86-64 Linux, or outside a proved build.

## Build and try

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

## Check the claims yourself

`tools/check-all.sh` runs these steps, in order and with one line for each, and skips what your machine cannot run. A run with
skipped steps says so in its last line and exits with 3, unless `--allow-skips` is given; a failed step makes it 1.

| Step | What it runs | Needs |
|---|---|---|
| `docs` | the README shows the two examples as they are | `python3` |
| `rules` | no build rule turns proofs off, except `tests/plain`, which is run and not proved | `grep` |
| `antt` | AnTT accepts the definitions and lemmas, with no hole and no axiom (`tools/check-antt.sh`) | AnTT's checker (see below) |
| `plain` | the code with its clauses stripped, run as plain Rust: `tests/model`, ratatui's lines, 20,000 cropped lines, the demo; the 256 Braille names; `tests/oracle`, whose output is `tests/plain/src/expected.txt` | `cargo`, `python3` |
| `ratatui` | the library's lines and symbols against ratatui's own functions (`tools/compare-with-ratatui.sh`) | `cargo`, `python3`, `curl`, network |
| `proved` | the proved build of the library, `tests/app` (a small proved program that uses every kind of call), `tests/demo` and both examples; `bazel test //tests/...`, which runs `tests/model` (proved) and `tests/plain` (run only) on the Rattle build | the compiler, Bazel |
| `refused` | each of the 15 planted bugs in `tests/refused` is refused by the proved build where `expected.txt` says; one more builds and is caught by the tests that run the code | the compiler, Bazel |

Environment variables, all optional: `ANTT_CHECK` (the command that checks an AnTT folder; the default is `antt check` built in
`.cache/upstream/antt/target/release/`), `BAZEL` (the Bazel command) and `RATTLE_WORKSPACE` (another Bazel workspace that depends on
this repository as the module `raisedot`; proved builds then run there). Steps by name: `tools/check-all.sh antt plain`.

AnTT's checker is part of the Rattle checkout: run `cargo build --release -p antt` in `.cache/upstream/antt`. That takes about
15 minutes, and its README says what else it needs.

The `refused` step builds patched copies of this repository. Without `RATTLE_WORKSPACE`, the copy in `.scratch/refused` is a Bazel
workspace of its own, which proves Rattle's library a second time and keeps another 7 GB. To have one tree for everything, make a
folder with the `MODULE.bazel` shown under "Use", `.bazelversion` and `.bazelrc`, and name it in `RATTLE_WORKSPACE`.

The comparison with ratatui:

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
tests, the comparison with ratatui and the planted bugs. `examples/` programs that the README quotes. `tools/` the scripts.

## Licence

MIT, see `LICENSE`. `tests/oracle` transcribes three functions of ratatui, also MIT; that licence text is in
`tests/oracle/LICENSE-ratatui`.
