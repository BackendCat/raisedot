# Architecture

raisedot goes from shapes, text and pictures to what a terminal has to be sent. No files, no keys, no time, no loop: those belong to
the program, or to a TUI library, which takes the cells of a frame and sends them itself.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="diagrams/img/dark/split.svg">
  <img src="diagrams/img/light/split.svg" alt="Three boxes in a row. A reader makes pictures: from PNG, JPEG, video frames, or the crate solid, which shows a model as seen by a camera. It gives a Picture to raisedot, where Frame::blocks, dots and ascii turn it into cells, and Screen::show keeps only the cells that changed. raisedot gives a String to your program, which has the files, time, keys and the terminal's modes, and writes the text.">
</picture>

For pixels, `Picture` is the only door. A photo is one `Picture`, and a video is a loop over them, so there is no call for video:

```rust
for picture in pictures {
    print!("{}", screen.show(Frame::blocks(&picture)));
    // Flush, then wait for the next one.
}
```

A frame of a film that already lies in memory needs no `Picture` of the full size: `RawPixels::fitted` makes the small one from its bytes.

This is also why everything inside can be proved. What raisedot returns depends only on what it was given.

## The parts

Each type is made from the one before it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="diagrams/img/dark/parts.svg">
  <img src="diagrams/img/light/parts.svg" alt="Four types and two crates beside them. The crate solid, with models, camera and light, makes a Picture, a colour for each pixel. A Picture becomes a Canvas of dots by dither, an image in the crate pixels by show, or a Frame by blocks, dots and ascii. A Canvas goes into a Frame, a character and two colours for each cell, by draw. A Frame goes to a Screen, which remembers the frame that the terminal shows, by show.">
</picture>

Why there are four and not one:

- A **Canvas** has only lit and dark dots. So a shape is one function from a dot to yes or no, and one clause, `Draws shape`, covers
  all of them. The outline of a rectangle, a circle and an ellipse is defined once: the dots of the filled
  shape that have a neighbour outside. That of a polygon is the lines between its points.
- A cell can show one ink. Colour therefore belongs to the **Frame**, and a drawing in several colours is several canvases,
  laid over each other. They are also the layers that `topmost` looks through for a click.
- A **Picture** has a colour for each pixel, which no cell can show. The three looks each give up something else: `blocks` keeps
  two colours of eight pixels, `dots` the brightness of each pixel, `ascii` one brightness and one colour. The number of dots and the step of the ramp follow the light, not the stored
  number, so that dark and bright parts of a shape stay apart.
- A **Screen** is the only part with a memory: the last frame. What it sends is a list of commands (go there, this ink, this
  character). [`specs/Terminal.antt`](../../specs/Terminal.antt) says what a terminal does with each, and `show` is proved
  against that.

## Where things are

| Folder | |
|---|---|
| `src/` | the code: one file for each family of shapes, and `picture`, `raw`, `light`, `blocks`, `looks`, `frame`, `screen`, `columns` |
| `solid/` | a crate for itself: models, camera, light, triangles, and the lines of a drawing |
| `pixels/` | a crate for itself: a picture as true pixels, in the protocol of kitty |
| `specs/` | what the calls promise. Read these to know what is proved |
| `lemmas/`, `proofs/` | theorems about the descriptions, and the answers that the compiler asks for |
| `tests/`, `examples/` | programs that run, and planted bugs that have to be refused |

The diagrams are in [`diagrams/`](diagrams), and `tools/draw-diagrams.sh` renders them.
