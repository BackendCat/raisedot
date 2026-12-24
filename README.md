# raisedot

Draw lines and dots in a terminal from a [Rattle](https://github.com/anthropics/rattle) program. Every drawing call is proved to light the right dots, also when a line leaves the canvas.

[![Rattle at commit 3237c14](https://img.shields.io/badge/Rattle-3237c14-5cc8b8)](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
[![platform: x86-64 Linux](https://img.shields.io/badge/platform-x86--64%20Linux-e9a93c)](#limits)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

Rattle is a Rust-like language whose compiler checks proofs about the code. It is a research preview that you build from source, which takes hours: see [Install](#install).

![Two lines cross on a canvas of 16 by 16 dots, from corner to corner. One character is enlarged: it holds 2 by 4 dots.](docs/example.svg)

## Example

```rust
#![targets("x86_64-linux")]

use raisedot::Canvas;

#[unconfined] // allows printing
fn main() {
    let mut canvas = Canvas::new(8, 4);
    canvas.line((0, 15), (15, 0));
    canvas.line((0, 0), (15, 15));
    print!("{}", canvas.render());
}
```

It prints four lines of eight Braille characters, the picture above:

```text
⠑⢄⠀⠀⠀⠀⡠⠊
⠀⠀⠑⢄⡠⠊⠀⠀
⠀⠀⡠⠊⠑⢄⠀⠀
⡠⠊⠀⠀⠀⠀⠑⢄
```

A canvas is sized in characters and drawn on in dots. A character is 2 dots wide and 4 high. The dot `(0, 0)` is at the top left, and `y` grows down.

## Install

First [build Rattle](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source) at commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`. Its README gives four to six hours on 12 cores, with 32 GiB of memory. You also need AVX2 and [Bazelisk](https://bazel.build/install/bazelisk) as `bazel`.

Then make a folder with five files. `.bazelversion` and `.bazelrc` are copies of the ones in this repository, and `src/main.rt` is the example above. `MODULE.bazel` names both dependencies:

```starlark
bazel_dep(name = "raisedot")
git_override(
    module_name = "raisedot",
    remote = "https://github.com/BackendCat/raisedot.git",
    tag = "v0.1.1",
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
    name = "hello",
    deps = [
        "@raisedot",
        "@rattle//library/std",
    ],
)
```

`bazel run //:hello` checks the proofs, compiles and prints the picture. The first run also checks Rattle's own library: some minutes, up to 14 GiB of memory.

Without Rattle, `tools/plain-rust.sh` in a clone strips the contracts and runs the tests as plain Rust. That proves nothing.

## Drawing

Coordinates are `i32` and may lie anywhere. What falls outside the canvas is not drawn.

| Call | Effect |
|---|---|
| `Canvas::new(columns: u16, rows: u16)` | An empty canvas |
| `line(start: (i32, i32), end: (i32, i32))` | Lights a straight line, both ends included |
| `set(x, y)`, `unset(x, y)`, `toggle(x, y)` | Change one dot |
| `is_set(x, y) -> bool` | Tells whether a dot is lit; `false` off the canvas |
| `merge(&other)` | Adds the dots of another canvas, top left on top left |
| `clear()` | Turns every dot off |
| `render() -> String` | The text, with a line break after each row |
| `push_row(row: u16, text: &mut String)` | Appends one row, without a line break |
| `columns()`, `rows() -> u16` | The size in characters |
| `width()`, `height() -> i32` | The size in dots |

`push_row` is for text beside the picture, such as a frame. It is the only call with a condition: your program has to prove `row < canvas.rows()`. A loop over `0..canvas.rows()` does that, with the file in the next section, as in [`examples/framed`](examples/framed). A `usize` length for `new` needs `as u16`, which is a goal too: under 65,536.

## Prove your own function

Goals of your code, such as `push_row-requires` or an overflow in `canvas.height() - 1`, stay open unless the default tactic is on. Copy the four lines of [`proofs/Lib.antt`](examples/framed/proofs/Lib.antt) into your project. Then a function can promise something about the picture ([`examples/prove`](examples/prove)):

```rust
ghost { from Rattle.raisedot.specs use lit_at, on_canvas };

fn mark_corner(canvas: &mut Canvas)
    requires { on_canvas canvas.old 0 0 ≡ true }
    ensures { lit_at canvas.new (pos 0) (pos 0) ≡ true }
{
    canvas.set(0, 0);
}
```

Write `Rattle.raisedot.specs`, not the `specs.lit_at` of the messages: `specs` in your crate is your own. Dots in a clause are `ℤ`: `pos 0`, not `0`.

## Guarantees

In a build with proofs, the compiler has checked these for every canvas and every pair of `i32` coordinates, not for a sample:

- Every call returns, and none panics.
- `line` lights the dots of the line and changes no others. It has no gaps, each dot is within half a dot of the true line, and swapping the ends gives the same dots. Cutting it at the edge moves none.
- The text shows every dot of the canvas.

A proof compares the code with a written description, here [`specs/Lib.antt`](specs/Lib.antt). It cannot tell whether that is what you want: one [test patch](tests/refused) puts the same rounding mistake into both, and only the tests, which compare with [ratatui](https://github.com/ratatui/ratatui), find it.

## Limits

- There is no color, no text and no shape other than the line.
- In a build without proofs, nothing checks the row given to `push_row`, and a wrong one reads other memory.
- A program that runs out of memory or stack aborts.
- The Rattle compiler is not itself verified. Its [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md) lists what you trust.
- The terminal's font needs the Braille characters, and a screen reader reads them as Braille letters.

## Documentation

- [`docs/api.md`](docs/api.md): every call with its clauses, the lemmas for callers
- [`docs/verification.md`](docs/verification.md): every theorem, what the proofs rest on, `tools/check-all.sh`
- [`examples/`](examples): the programs above, with their output
- [CHANGELOG](CHANGELOG.md), [CONTRIBUTING](CONTRIBUTING.md), [SECURITY](SECURITY.md)

## License

[MIT](LICENSE). `tests/oracle` contains code from ratatui, also under [MIT](tests/oracle/LICENSE-ratatui).
