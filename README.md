# raisedot

Draw dots and lines in the terminal from a Rattle program. A canvas packs eight dots into each character cell and renders to
a string of Braille characters. The drawing is proved against a specification, including lines that leave the canvas.

```text
⠑⢄⠀⠀⠀⠀⡠⠊
⠀⠀⠑⢄⡠⠊⠀⠀
⠀⠀⡠⠊⠑⢄⠀⠀
⡠⠊⠀⠀⠀⠀⠑⢄
```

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

## Usage

raisedot is a Bazel module, fetched from GitHub. Rattle itself is a local checkout with its compiler built (see
[Building and testing](#building-and-testing)), and the path names the `rattle/` folder in it. In `MODULE.bazel`:

```python
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/path/to/rattle/rattle")

bazel_dep(name = "raisedot")
archive_override(
    module_name = "raisedot",
    strip_prefix = "raisedot-0.1.0",
    urls = ["https://github.com/BackendCat/raisedot/archive/refs/tags/v0.1.0.tar.gz"],
)
```

In `BUILD.bazel`:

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

Copy `.bazelversion` and `.bazelrc` from this repository, and put the program above in `src/main.rt`. `bazel run //:program`
proves it, compiles it and prints the picture.

## API

Sizes are in character cells, 2 dots wide and 4 high. Dots have `i32` coordinates, with (0, 0) at the top left and `y` growing
down. Anything drawn off the canvas is cut at its edge.

| Call | |
|---|---|
| `Canvas::new(columns, rows)` | an empty canvas |
| `columns()`, `rows()` | the size in cells |
| `width()`, `height()` | the size in dots |
| `set(x, y)`, `unset(x, y)`, `toggle(x, y)` | change one dot |
| `is_set(x, y)` | whether a dot is lit; `false` off the canvas |
| `line((x0, y0), (x1, y1))` | draws a line, both ends included |
| `clear()` | turns every dot off |
| `merge(&other)` | adds the dots of another canvas, of any size, with the top left corners together |
| `render()` | the picture as a `String`, with a line break after each row |
| `push_row(row, &mut text)` | appends one row without a line break, for programs that lay out rows themselves |

`push_row` requires `row < rows()`, and the proof of your program has to show it. A loop over `0..canvas.rows()` is enough, as in
[`examples/framed`](examples/framed/src/main.rt).

## Guarantees

The compiler proves the following in every proved build:

- Every call returns, and none panics, as long as `push_row` gets a row that exists.
- `line` lights exactly the dots of the line on the canvas. Each is within half a dot of the true line, there are no gaps, and
  the direction does not matter.
- Cutting a line at the edge moves none of its dots, wherever in `i32` its ends are.
- `set`, `unset` and `toggle` change their own dot and no other.
- `render` shows exactly the dots of the canvas, and every dot can be read back from the text.
- `merge` adds exactly the dots of the other canvas that fall on this one.
- Shapes drawn with `set`, `line` and `merge` can come in any order, and drawing one twice is the same as drawing it once.
- Only `new`, `render` and `push_row` allocate memory. Drawing does not.

Tests compare the dots with those of ratatui's line function on every line of a 14x14 grid and on 20,000 random lines. They
also check the numbering of the dots against the Unicode names of all 256 Braille characters. Details and how to re-check:
[docs/verification.md](docs/verification.md).

## Limitations

- x86-64 Linux is the only target.
- In a build without proofs, nothing checks the row given to `push_row`, and a wrong one reads other memory.
- Running out of memory or stack aborts the program.
- A line that leaves the canvas can have other dots than ratatui's `Line`, which clips it in floating point first.
- The proofs rely on Rattle's compiler, a research preview whose front end is not verified.
- How the dots look depends on the terminal's font.

## Building and testing

The Rattle compiler has to be built from source, at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56` of
https://github.com/anthropics/rattle. That takes three to six hours. Ours has the sha256
`f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`. You also need x86-64 Linux with
AVX2, Bazelisk, 14 GiB of memory and 7 GB of disk.

```sh
mkdir -p .cache && ln -s /path/to/rattle .cache/upstream   # the folder that has rattle/ and antt/
bazel build //:raisedot //examples/...
bazel test //tests/...
tools/check-all.sh                                         # everything, or what your machine has the tools for
```

The first proved build also proves Rattle's library and takes a few minutes.

## License

MIT, see [LICENSE](LICENSE). `tests/oracle` transcribes three functions of ratatui, also MIT, with the license text in
[`tests/oracle/LICENSE-ratatui`](tests/oracle/LICENSE-ratatui).
