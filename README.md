# raisedot

Drawing for terminal programs in [Rattle](https://github.com/anthropics/rattle): shapes, colour, text, pictures, and frames that move. Every shape is proved to light the right dots, and every update to show the right frame.

[![Rattle at commit 3237c14](https://img.shields.io/badge/Rattle-3237c14-5cc8b8)](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
[![platform: x86-64 Linux](https://img.shields.io/badge/platform-x86--64%20Linux-e9a93c)](#limits)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

Rattle is a Rust-like language whose compiler checks proofs about the code. It is a research preview that you build from source, which takes hours: see [Install](#install).

![A sailing boat with two white sails and a red hull, all of dots, on a sea at sunset in blocks of colour. Three birds are curves, and a line of text says: shapes, pictures and text in cells.](docs/evening.svg)

[`examples/evening`](examples/evening) prints this.

## Example

```rust
#![targets("x86_64-linux")]

use raisedot::{Canvas, Frame, Rgb};

#[unconfined] // allows printing
fn main() {
    let mut face = Canvas::new(16, 8);
    face.circle((15, 15), 15);
    let mut hands = Canvas::new(16, 8);
    hands.line((15, 15), (9, 11));
    hands.line((15, 15), (24, 9));

    let mut frame = Frame::new(16, 8);
    frame.draw(&face, Some(Rgb::new(92, 200, 184)));
    frame.draw(&hands, Some(Rgb::new(233, 169, 60)));
    frame.write(7, 1, "12", None);
    frame.write(5, 5, "10:10", None);
    print!("{}", frame.render());
}
```

It prints eight lines of characters, a teal clock face with amber hands:

```text
   ⡠⠔⠒⠉⠉⠉⠑⠒⠤⡀   
 ⡠⠊    12   ⠈⠢⡀ 
⢰⠁  ⢀     ⢀⠤⠂ ⢱ 
⡇    ⠉⠢⢄⠤⠊⠁    ⡇
⢇             ⢀⠇
⠘⡄   10:10    ⡜ 
 ⠈⠢⡀        ⡠⠊  
   ⠈⠑⠒⠤⠤⠤⠔⠒⠉    
```

Everything is sized in character cells. A cell holds 2 by 4 dots. The dot `(0, 0)` is at the top left, and `y` grows down.

## Install

First [build Rattle](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source) at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`. Its README gives four to six hours on 12 cores, with 32 GiB of memory. You also need AVX2 and [Bazelisk](https://bazel.build/install/bazelisk) as `bazel`.

Then make a folder with five files. `.bazelversion` and `.bazelrc` are copies of the ones in this repository, and `src/main.rt` is the example above. `MODULE.bazel` names both dependencies:

```starlark
bazel_dep(name = "raisedot")
git_override(
    module_name = "raisedot",
    remote = "https://github.com/BackendCat/raisedot.git",
    tag = "v0.2.0",
)

bazel_dep(name = "rattle")
local_path_override(
    module_name = "rattle",
    # the rattle/ folder in the checkout
    path = "/path/to/rattle/rattle",
)
```

`BUILD.bazel` describes the program:

```starlark
load(
    "@rattle//bazel:rules.bzl",
    "rattle_binary",
)

rattle_binary(
    name = "clock",
    deps = [
        "@raisedot",
        "@rattle//library/std",
    ],
)
```

`bazel run //:clock` checks the proofs, compiles and prints the clock. The first run also checks Rattle's own library: some minutes, up to 14 GiB of memory.

Without Rattle, `tools/plain-rust.sh` in a clone strips the contracts and runs the tests as plain Rust. That proves nothing.

## Drawing

Draw dots on a `Canvas`, lay canvases and text into a `Frame`, and print it. Points are `(x, y)` in `i32` and may lie anywhere: what falls outside is left out. Cells and sizes are `u16`.

| Call | Effect |
|---|---|
| **`Canvas`**: `line`, `polyline`, `polygon`, `rectangle`, `circle`, `ellipse` | Lines and outlines, ends included |
| `fill_polygon`, `fill_rectangle`, `fill_circle`, `fill_ellipse` | The same shapes, filled |
| `quadratic(start, control, end)`, `cubic(start, first, second, end)` | Curves |
| `set`, `unset`, `toggle`, `is_set(x, y)`, `merge(&other)`, `clear()` | One dot, or all |
| `symbol(column, row)`, `render()` | One cell as a character, or all as text |
| **`Frame`**: `draw(&canvas, ink)` | Lays the canvas over the frame, in one colour |
| `write(column, row, text, ink)` | One character in each cell |
| `render()`, `text()` | The frame as text, with its colours or without, for a log or a file |
| `at`, `put(column, row, cell)`, `paste(column, row, &other)` | One cell, or a whole frame |
| **`Picture`**: `from_rgba`, `from_fn(width, height, rule)`, `at`, `put(x, y, colour)`, `scaled`, `fitted`, `cropped` | A colour for each pixel |

An ink of `None` is the terminal's own colour. Where two canvases meet in a cell, the later one gives its colour. For clicks, `topmost(&canvases, column, row)` tells which canvas shows in a cell: give each object its own.

## Looks

A look is one function from a `Picture` to what shows it. [`examples/looks`](examples/looks) prints the first three side by side.

| Look | Call | What it keeps |
|---|---|---|
| Blocks | `Frame::blocks(&picture)` | Two colours in each cell, the most colour that characters have |
| Dots | `Frame::dots(&picture)` | The light of each pixel as dots, and one colour in each cell |
| Letters | `Frame::ascii(&picture, ASCII_RAMP)` | One brightness and one colour in each cell. The ramp can be yours |
| Lines | `view.lines(&model, camera)` of the crate `solid` | The outline and sharp edges of a model, for `Canvas::line` |
| True pixels | `Projector::show(&picture, columns, rows)` of the crate `pixels` | Everything, in terminals that know [kitty's images](https://sw.kovidgoyal.net/kitty/graphics-protocol/) |

A picture comes from bytes, or from a rule: `Picture::from_fn` asks for the colour of each pixel, which makes it a shader. [`examples/shader`](examples/shader) moves one.

There are three crates here, and each can be used alone: `@raisedot` for cells, `@raisedot//solid` for a `Picture` of a triangle model as seen by a camera, and `@raisedot//pixels`.

## Moving pictures

```rust
let mut screen = Screen::new();
for frame in frames {
    print!("{}", screen.show(frame));
    // Flush, then wait for the next frame.
}
```

The first `show` returns the whole frame, each later one only the cells that changed, and an unchanged frame gives an empty text.

**A whole frame clears the whole display first.** So print `\x1b[?1049h` at the start, which gives your program a screen of its own, and `\x1b[?1049l` at the end, which brings the old one back. For a few lines among others, such as a progress bar, print `frame.render()` instead.

Call `screen.forget()` when the terminal may show something else by now, and the next frame is whole again: after another program wrote to it, when the user asks with Ctrl+L, and at every change of the window's size, even if the frame stays as large as it was. In [`examples/moving`](examples/moving), 32 frames of a moon around a planet take 2.4 kB. Keys, time and the terminal's modes are up to your program.

## In a TUI

A TUI library owns the screen and sends the changes itself, so `Screen` has no place there. A widget is a loop that copies cells. This one is for the port of ratatui in [rattle-libs](https://github.com/johnpyp/rattle-libs/tree/main/lib/tui):

```rust
struct Drawing<'a>(&'a Frame);

impl Widget for Drawing<'_> {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        let colour = |colour: Option<Rgb>| colour.map_or(Color::Reset, |it| Color::Rgb(it.red, it.green, it.blue));
        for row in 0..area.height.min(self.0.rows()) {
            for column in 0..area.width.min(self.0.columns()) {
                let cell = self.0.at(column, row);
                buffer[(area.x + column, area.y + row)]
                    .set_char(cell.symbol)
                    .set_fg(colour(cell.ink))
                    .set_bg(colour(cell.paper));
            }
        }
    }
}
```

`at` gives a cell as a terminal shows it. A control character has become a mark by then, so no text of yours can send commands through the widget.

## What it does not do, and who does

- **Windows, keys and the mouse:** a TUI library, such as [`lib/tui`](https://github.com/johnpyp/rattle-libs/tree/main/lib/tui) with [`lib/crossterm`](https://github.com/johnpyp/rattle-libs/tree/main/lib/crossterm) in rattle-libs.
- **Image files and video:** a decoder. `ffmpeg` turns nearly everything into plain pixels, and a video is a loop over pictures.
- **Time and easing:** your program. A drawing here depends only on what it was given.

## Guarantees

In a build with proofs, the compiler has checked these for every input, not for a sample:

- Every call returns, and none panics.
- Each shape lights its own dots and no others. A line has no gaps, and each dot is within half a dot of the true line. A filled circle has the dots nearer than `radius + 1/2`. An outline always fits its filled shape. The edge of the canvas moves no dot.
- `draw`, `write`, `put` and `paste` change the cells that they name and no others.
- After the text of `show`, a terminal with room for the frame shows it. A difference counts on what the frame before left there; a whole frame counts on nothing. No control character of yours gets through.

A proof compares the code with a written description: here `Lib`, `Shapes`, `Frames`, and `Terminal` in [`specs`](specs). If a description is wrong, its proof does not notice. One [test patch](tests/refused) puts the same rounding mistake into both, and only the tests find it.

## Limits

- How well a look resembles its picture is tested, not proved. `solid` and `pixels` are proved safe in memory, and `pixels` also to return.
- No sixel images, and no octants, the finer blocks of Unicode 16, which few fonts have yet.
- Each character has to be one column wide. Most Chinese characters and emoji are two, and shift the rest of their row.
- Colours are 24-bit, with no fallback for terminals of 256 colours.
- The promise of `show` is about a terminal as it starts: the whole text arrives, a character replaces the one before it, and places count from the top left corner of the window. [More on that](docs/verification.md#what-the-proofs-rest-on).
- `Canvas::push_row` has a condition, `row < canvas.rows()`. A build with proofs refuses a caller that could break it.
- A program that runs out of memory or stack aborts.
- The Rattle compiler is not itself verified. Its [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md) lists what you trust.
- A screen reader reads the dots as Braille letters.

## Documentation

- [`docs/architecture/overview.md`](docs/architecture/overview.md): how the parts fit together, in two pictures
- [`docs/api.md`](docs/api.md): every call with its clauses, and proofs about your own drawing functions
- [`docs/verification.md`](docs/verification.md): every theorem, what the proofs rest on, `tools/check-all.sh`
- [`examples/`](examples): programs with their output
- [CHANGELOG](CHANGELOG.md), [CONTRIBUTING](CONTRIBUTING.md), [SECURITY](SECURITY.md)

## License

[MIT](LICENSE). `tests/oracle` contains code from ratatui, also under [MIT](tests/oracle/LICENSE-ratatui).
