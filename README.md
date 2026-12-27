# raisedot

Drawing for terminal programs in [Rattle](https://github.com/anthropics/rattle): shapes, colour, text, pictures, and frames that move. <br>
Every shape is proved to light the right dots. The proof that each update shows the right frame assumes the frame fits, each character takes one column and all the text reaches the [terminal](#limits).

To use it in your own Rattle project, copy the [complete example](docs/first-use.md) and build it. Before you move to a newer version, read [what can change](docs/guarantees.md#using-another-release).

[![proved build](https://github.com/BackendCat/raisedot/actions/workflows/proved.yml/badge.svg)](https://github.com/BackendCat/raisedot/actions/workflows/proved.yml)
[![Rattle at commit 3237c14](https://img.shields.io/badge/Rattle-3237c14-5cc8b8)](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
[![platform: x86-64 Linux](https://img.shields.io/badge/platform-x86--64%20Linux-e9a93c)](#limits)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

[Install](#install) | [Drawing](#drawing) | [Looks](#looks) | [Moving pictures](#moving-pictures) | [Guarantees](#guarantees)

Rattle is a Rust-like language whose compiler checks proofs about the code. It is a research preview.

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

You need Rattle at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`, an x86-64-v3 processor, and [Bazelisk](https://bazel.build/install/bazelisk) as `bazel`. [rattle-prebuilt](https://github.com/BackendCat/rattle-prebuilt) has that Rattle already built, unofficially. [Building it yourself](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source) takes hours.

In an empty folder on x86-64 Linux, use Bash, curl, GNU tar, zstd, sha256sum and GCC:

```sh
command -v bazel >/dev/null &&
  curl -fL https://github.com/BackendCat/raisedot/archive/refs/tags/v0.3.1.tar.gz | tar -xz &&
  cd ./raisedot-0.3.1 && mkdir -p .cache/upstream &&
  curl -fL https://github.com/BackendCat/rattle-prebuilt/releases/download/rattle-3237c1496/rattle-3237c1496-linux-x86_64.tar.zst -o .cache/compiler.tar.zst &&
  echo 'b731d6d0c3fdf9127c165cf757b36b632e22212b0be28afb4628922cb0bb698f  .cache/compiler.tar.zst' | sha256sum -c - &&
  tar --zstd -xf .cache/compiler.tar.zst -C .cache/upstream &&
  bazel run //examples/clock
```

The first run also checks Rattle's own library: 5 minutes in a test with empty caches, and up to **14 GiB of memory**.

For a program of your own, make a folder with copies of this repository's `.bazelversion` and `.bazelrc`, and the example above as `src/main.rt`. `MODULE.bazel` names both dependencies:

```starlark
bazel_dep(name = "raisedot")
git_override(
    module_name = "raisedot",
    remote = "https://github.com/BackendCat/raisedot.git",
    tag = "v0.3.1",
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

Replace `/path/to/rattle/rattle` with the absolute path to `.cache/upstream/rattle` from the clock download. `bazel run //:clock` checks the proofs, compiles and prints the clock.

If your own code needs proofs, start with [the four lines for `proofs/Lib.antt`](docs/api.md#set-up-a-project-that-proves-its-own-functions). Even adding one to an integer can require a proof that it fits.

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

For an outside label, write `frame.write(0, 0, &raisedot::one_column(title), None)`.
A tab becomes `\u{9}`, a rocket becomes `\u{1f680}`. Leave room for the spelling.
With only two columns left, the rocket would show as `\u`. The text is for display.
Keep the original name for opening the file. See [Limits](#limits) for East Asian widths.

## Looks

A look turns a picture or model into characters or pixels for the terminal. [`examples/looks`](examples/looks) prints the first three side by side.

| Look | Call | What it keeps |
|---|---|---|
| Blocks | `Frame::blocks(&picture)` | Two colours in each cell, the most colour that characters have |
| Dots | `Frame::dots(&picture)` | The light of each pixel as dots, and one colour in each cell |
| Letters | `Frame::ascii(&picture, ASCII_RAMP)` | One brightness and one colour in each cell. The ramp can be yours |
| Lines | `view.lines(&model, camera)` of the crate `solid` | The outline and sharp edges of a model, for `Canvas::line` |
| True pixels | `Projector::show(&picture, columns, rows)` of the crate `pixels` | Everything, in terminals that know [kitty's images](https://sw.kovidgoyal.net/kitty/graphics-protocol/) |

`Picture::from_fn` asks a rule for the colour of each pixel, which makes it a shader. [`examples/shader`](examples/shader) moves one.

Three crates, each usable alone: `@raisedot` for cells, `@raisedot//solid` for a `Picture` of a triangle model, and `@raisedot//pixels`.

## Moving pictures

```rust
let mut screen = Screen::new();
print!("{}", Screen::ENTER);
for frame in frames {
    print!("{}", screen.show(frame));
    // Flush, then wait for the next frame.
}
print!("{}", Screen::LEAVE);
```

`show` sends whole frames at first, after resize and after `forget`. Later changes send individual cells,
or a whole changed row if it has or had a symbol of unknown width. [32 frames](examples/moving) take **2.4 kB**.

**A whole frame clears the display.** `ENTER` requests an alternate screen and hides the cursor. `LEAVE` shows it even if hidden before, resets attributes and leaves that screen. Handle Ctrl+C as in [stream](examples/stream) to send it. For progress among other lines use `frame.render()`.

Skip pictures as you like, but send all the text returned by each call to `show`. After `screen.forget()` the next frame is whole again. Call it after a failed or partial write, when another program wrote to the terminal, at Ctrl+L, and at a new window size.

## Films

`RawPixels` makes a small picture from pixels in your memory, without copying them all:

```rust
if let Some(film) = RawPixels::new(&bytes, 1920, 1080, PixelFormat::Rgb) {
    print!("{}", screen.show(Frame::blocks(&film.fitted(240, 160))));
}
```

`None` means that `bytes` is too short. The orders are `Rgb`, `Bgr`, `Rgba` and `Bgra`, and `with_row_bytes` takes rows with gaps. From these bytes to the text takes **4 ms** in a proved, optimized Rattle build ([`tests/speed`](tests/speed)) on a Core Ultra 9 285H. [`examples/stream`](examples/stream) plays what `ffmpeg` writes.

## What it does not do, and who does

- **Windows, keys and the mouse:** a TUI library, such as [`lib/tui`](https://github.com/johnpyp/rattle-libs/tree/main/lib/tui) with [`lib/crossterm`](https://github.com/johnpyp/rattle-libs/tree/main/lib/crossterm) in rattle-libs. [A short widget](docs/api.md#a-widget-for-a-tui) copies a `Frame` into it, without `Screen`.
- **Image files and video:** a decoder. `ffmpeg` turns nearly everything into plain pixels.
- **Time, easing and raw mode:** your program.

## Guarantees

In a proved build, for calls meeting their preconditions:

- `raisedot` and `pixels` return without panic. Memory or stack exhaustion can abort the program.
- Each shape lights its own dots and no others. A line has no gaps, and each dot is within half a dot of the true line. A filled circle has the dots nearer than `radius + 1/2`. The edge of the canvas moves no dot.
- `draw`, `write`, `put` and `paste` change the cells that they name and no others.
- `RawPixels` reads nothing outside its bytes.
- After the text of `show`, a terminal with room for the frame shows it, if each character is one column wide. An unchanged frame gives no text.
- `render` prints the same cells. No control character in your text gets through.

A proof compares the code with a written description, here in [`specs`](specs). If a description is wrong, its proof does not notice. One [test patch](tests/refused) puts the same rounding mistake into both, and only the tests find it.

**[All promises](docs/guarantees.md)**, what holds each, and what we do not promise.

## Limits

- How well a look resembles its picture is tested, not proved. `solid` is proved safe in memory only.
- No sixel images, and no octants of Unicode 16.
- Each character has to be one column wide. Most Chinese characters and emoji are two and usually not seen: the next cell covers their right half. One in the last column can scroll the screen, and that stays until `forget`. `one_column(title)` spells them: `\u{6e56}`. With East Asian widths, even blocks, Greek and Cyrillic can take two columns.
- `write` stops at the right edge, even after only part of an escape. Different names can look alike. Keep the original names for selecting files.
- Colours are 24-bit, with no fallback for 256 colours. For `NO_COLOR`, draw with `None`.
- A small file can hold a model that takes minutes. You can stop `solid::render_while` during drawing. There is no such check while `Model::new` prepares the model.
- The proof for `show` assumes the terminal's initial settings: the whole text arrives, a character replaces the one before it, and places count from the top left corner of the window. [More on that](docs/verification.md#what-the-proofs-rest-on).
- A program that runs out of memory or stack aborts.
- The Rattle compiler is not itself verified. Its [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md) lists what you trust.
- A screen reader reads the dots as Braille letters.

## Documentation

- [`docs/architecture/overview.md`](docs/architecture/overview.md): how the parts fit together, in two pictures
- [`docs/api.md`](docs/api.md): call types, clauses and proofs for your drawing functions
- [`docs/verification.md`](docs/verification.md): main theorems, assumptions and `tools/check-all.sh`
- [`examples/`](examples): programs with their output
- [CHANGELOG](CHANGELOG.md), [CONTRIBUTING](CONTRIBUTING.md), [SECURITY](SECURITY.md)

## License

[MIT](LICENSE). `tests/oracle` contains code from ratatui, also under [MIT](tests/oracle/LICENSE-ratatui).

AI agents (Claude and Codex) wrote the code, the proofs and the texts. [docs/guarantees.md](docs/guarantees.md) says what is proved, what is tested and what is trusted.
