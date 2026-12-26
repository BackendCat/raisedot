# What raisedot promises

The rows are about version 0.3.1. *Proof*: AnTT checked the clause or lemma that is named, for every input, in a build with proofs. *Tests* run the code
as plain Rust (`tests/plain`, `tests/model`) or in Rattle's own build (`pixels`, `solid`, `tests/stream`). They are named `file: function`.
**Nothing**: we mean it, and no check of ours holds it. A proof about the screen speaks of the terminal that `specs/Terminal.antt` describes. `tests/terminal.py`
compares that with one real terminal, tmux.

`solid` is proved safe in memory only, and `pixels` to return and not to panic. What they show rests on tests.

## Promises

**Draw dots**

| Promise | Held by | Where |
|---|---|---|
| `set`, `unset` and `toggle` change the dot (x, y) and no other. Off the canvas they change nothing, for every `i32` | proof, tests | `set`, `unset`, `toggle` (`Draws`, `Erases`, `Flips`); `model: unset_and_toggle_off_the_canvas_do_nothing` |
| Each Braille character shows the eight dots of its cell, where Unicode puts them | proof that it is the character of these dots, tests against Unicode's names and ratatui | `symbol_is_dots`; `tools/check-braille-names.py`, `model: each_of_the_256_patterns_spells_its_character` |
| A line has both its ends and no gaps, and each dot is at most half a dot from the true line | proof | `has_ends`, `no_gap_line`, `near_line` |
| It has the same dots drawn from either end, and the edge of the canvas moves none of them | proof, tests | `either_way`, `line` (`segment`); `cropping: cropping_moves_no_dot` |
| A circle or an ellipse has the dots nearer than `radius + 1/2`, so it is `2 * radius + 1` wide. A negative radius draws nothing | proof, tests | `fill_ellipse` (`oval`); `shapes: an_ellipse_is_its_definition` |
| An outline is the border of its filled shape, and the filled shape covers it | proof | `rectangle`, `ellipse` (`outline`), `fill_polygon` (`area`) |
| A polygon that crosses itself is filled where the number of sides to the left is odd. Two with a side in common leave no gap | proof | `fill_polygon` (`area`) |
| A curve starts and ends at its end points, has no gaps, and is within 1.25 dots of the exact curve | proof for ends and gaps, tests for the distance | `quadratic`, `cubic` (`DrawsCurve`); `shapes: a_curve_stays_near_the_exact_one_and_leaves_no_part_out` |
| Canvases of any two sizes can be merged: their top left dots meet, and no dot gets another place | proof, tests | `merge`; `model: merge_keeps_each_dot_in_its_place_for_any_two_sizes` |
| `topmost` names the canvas whose dot shows in a cell | proof | `topmost` (`IsTopmost`) |

**Lay a frame**

| Promise | Held by | Where |
|---|---|---|
| `draw`, `write`, `put` and `paste` change the cells that they name and no others, and stop at the edge | proof | `Lays`, `Writes`, `Puts`, `Pastes` |
| A drawing over text hides only the characters where it has a dot | proof | `draw` (`Lays`) |
| A control character never gets out, neither by `show` nor by `render` and `text`: U+FFFD stands for it | proof, tests | `Brings`, `ArePrinted`, `lines`; `frames: a_name_cannot_send_commands`, `text_has_no_colours_and_no_commands` |
| A text from `one_column` takes one column for each character, and holds no character that is wide, has no width, or turns the direction | proof that all are in the table, tests of the table against Unicode | `all_one_column`; `tools/check-columns.py`, `frames: characters_of_no_known_width_are_spelled` |
| `render` prints each row's cells, and leaves the terminal without colours after it. `text` has the same symbols | proof, if every character is one column wide and the terminal at least as wide as the frame; tests | `render` (`ArePrinted`), `text` (`lines`); `frames: a_frame_is_pasted_where_it_fits` |

**Show a picture**

| Promise | Held by | Where |
|---|---|---|
| Pixels are only read inside your bytes. Too few bytes give `None` | proof for `RawPixels`; for `from_rgba` proof that nothing outside is read, tests for `None` | `HasPixels`, `IsView`; `frames: clear_pixels_show_what_is_behind` |
| Each format gives the colours in its order, with gaps between rows too | tests | `streams: a_stream_gives_the_picture_that_a_whole_copy_gives` |
| `fitted` keeps the shape, rounded down to whole pixels and at least 1, and is within the size asked for | proof | `fitted_size`, `fitted_fits` |
| A scaled pixel is the average light of what it covers. Enlarging by a whole number repeats pixels | tests | `streams: a_scaled_pixel_is_the_average_light_of_what_it_covers`, `frames: enlarging_repeats_pixels` |
| `cropped` has the size asked for, and is black outside the picture | proof | `IsCropped` |
| `blocks` shows a cell that has two colours split like one of its characters exactly | tests | `frames: a_shape_that_a_block_character_has_is_shown_exactly` |
| A brighter area gets more dots in `dots`, and a later letter in `ascii` | proof for which pixel is a dot, tests | `dither` (`shade`); `frames: light_becomes_as_many_dots`, `brighter_pixels_take_later_letters` |

**Move**

| Promise | Held by | Where |
|---|---|---|
| After the text of `show`, a terminal with room for the frame shows it, also where the frame before was another one | proof, if every character is one column wide; tests in tmux | `show` (`Brings`); `terminal.py: check` |
| A character that is not one column wide spoils at most itself and the cells beside it, and nothing once it is gone. One of two columns is usually not seen at all. In the last column it can do more: see below | tests in tmux | `terminal.py: check_odd`; `frames: what_follows_a_symbol_of_unknown_width_is_placed_anew`, `a_row_with_a_symbol_of_unknown_width_is_sent_whole` |
| `show` writes neither past the last column nor a line end, so the screen does not scroll | proof, with the same premise | `AreSure` |
| A frame that does not look different gives an empty text | proof, tests | `show` (`quiet`); `frames: an_unchanged_frame_sends_nothing` |
| A cell that did not change costs nothing, unless its row has or had a character of unknown width | tests | `frames: only_changed_cells_are_sent` |
| A frame takes at most 60 bytes for each cell and 40 more. Noise in every cell takes 41 | proof | `show` (`short`) |
| After another size, nothing of the old frame stays | proof for the cells of the new one, tests | `show` (`Brings`); `terminal.py: check`, `frames: a_new_size_is_sent_whole` |
| A terminal that knows mode 2026 shows each frame at once | nothing: the proof does not notice if the end of the mode is missing. The text is tested | `frames: only_changed_cells_are_sent` |
| `LEAVE` gives the screen, the cursor and the colours back, also after a frame that was cut anywhere | tests in tmux, and that `examples/stream` sends it on every way out | `terminal.py: check_cuts`; `tests/stream/check.py` |

**Use true pixels (`pixels`)**

| Promise | Held by | Where |
|---|---|---|
| A picture goes out in pieces of at most 4096 letters, as the protocol wants them, and the terminal is told not to answer | tests | `pixels: a_large_image_goes_in_pieces`, `the_next_image_comes_before_the_last_one_goes` |
| The next picture is there before the last one goes, and `remove` takes away both and none of another slot | tests of the text | `pixels: projectors_with_different_slots_share_no_image` |
| The picture stays within `columns` by `rows` cells, and with 0 of either nothing is shown | tests of the text; what the terminal does by the protocol's page | `pixels: a_picture_in_no_cells_leaves_no_image`, `the_next_image_comes_before_the_last_one_goes` |

**Look at a model (`solid`)**

| Promise | Held by | Where |
|---|---|---|
| The nearer face hides the other, in either order | tests | `solid: the_nearer_face_hides_the_other_in_either_order` |
| At zoom 1 the whole model is seen from each side | tests with one model from the front | `solid: a_model_fills_the_picture_but_does_not_leave_it` |
| It looks the same whatever its units, from 10^-40 to 10^18, but for a few pixels at its edges | tests | `solid: a_model_is_shown_whatever_its_units` |
| `render_while` and `lines_while` stop at the first no, also in the middle of a face, and give what was drawn until then | tests | `solid: a_huge_face_can_be_stopped_in_its_middle`, `a_million_faces_can_be_stopped_before_the_next`, `a_drawing_in_lines_can_be_stopped` |
| Faces with places that are no finite numbers, or with a paint that is not there, are left out, and the rest is shown | tests | `solid: broken_faces_are_left_out` |

**In any program**

| Promise | Held by | Where |
|---|---|---|
| No call of `raisedot` or `pixels` panics or runs for ever. Too little memory aborts | proof | `#![total]` |
| The time of a line, a rectangle or an ellipse depends on the canvas and not on the numbers. A curve takes at most 10 ms more | nothing, [measured](#how-long-it-takes) | |
| The library prints, reads and opens nothing | proof for `raisedot` | `specs/Allows.antt` |
| Drawing on a canvas takes no memory | proof | `specs/Allows.antt` |

## Together

| Promise | Held by | Where |
|---|---|---|
| Frames may be skipped before `show`, and texts of `show` not. After `forget` the next text repairs everything | proof for what `forget` starts from, tests | `Kept`; `frames: a_forgotten_frame_is_sent_whole` |
| A cell where only the colour changed is sent, and no colour runs into the next cell or stays after the frame | proof | `Shows` |
| Text from `one_column` beside a drawing keeps the drawing in its columns in every later frame | proof, with the table | `all_one_column`, `Brings` |
| `RawPixels::fitted` gives what a whole copy and `Picture::fitted` give | tests | `streams: a_stream_gives_the_picture_that_a_whole_copy_gives` |
| Two crates in one frame: `lines` of a `View` hides what the picture of the same `View` hides | tests with a cube | `solid: a_cube_from_the_front_is_drawn_as_one_square` |

## How long it takes

Measured as optimized plain Rust on one laptop, with a canvas of 200 by 60 cells:

| Call | Time |
|---|---|
| The longest line | 5 us |
| The longest curve | 10 ms |
| `fill_polygon` with 100, 1000, 10,000 points that all cross the canvas | 8 ms, 0.14 s, 1.2 s |
| `blocks` and `show` with noise | 1.5 ms, 490 kB of text |

## What we rely on

- **AnTT and Rattle's compiler.** If wrong, the proofs may be, or the program is another one.
- **The terminal does what `specs/Terminal.antt` says.** A scrolling region, insert mode or an East Asian setting of widths breaks that, and the frame with it.
- **All text arrives.** After an error or a cut, call `forget`.
- **The font** has Braille and block characters of one width.

## What we do not promise

- **A terminal in order after your program died.** Only the program can catch a signal: see `examples/stream`. After `kill -9`, the command `reset` helps.
- **That `write` knows widths.** Send each text that you did not write yourself through `one_column`. A character of two columns is usually not seen at all. In the last
  column it goes on to the next line, and scrolls the whole screen if that was the last, and that stays until `forget`. Marks that turn the direction can make a terminal show the row in another order. `render` and `text` print such characters as they are.
- **Colours on terminals without 24 bits, or `NO_COLOR`.** Ask for them in your program, and draw with an ink of `None`.
- **A frame larger than the window.** Ask for the size, and cut the frame.
- **That a window that changed shows a frame of the same size again.** Call `forget`.
- **The picture itself.** How near a look comes to it is a matter of taste, and tested on small examples. `blocks` averages stored numbers, so fine detail comes out darker than in `scaled`.
- **A quick `fill_polygon` with thousands of points.** Its time grows faster than their number.
- **A quick `solid::render`.** It takes the number of faces times the pixels that each covers. A small file by a stranger can have a million that cover everything, so use `render_while` for it. `Model::new` can't be stopped.
- **A model of extreme size.** Faces with a corner farther than about 10^19 from the origin are left out.
- **The shape of a picture in `pixels`.** If it isn't that of the cells, some terminals stretch it, and newer ones put bars beside it.
- **`QUESTION` in tmux and screen.** They take it for a title, and the pane keeps that name. Don't ask there.
- **Pictures over a text, or text over one, with `pixels`.** Clear the cells yourself.

## Using another release

The [caller](first-use.md) pins v0.3.1. Within 0.x, public types, error cases
and proof imports may change between minor releases. Rebuild the caller
and its proofs before upgrading. Check any file compatibility promises
separately.
