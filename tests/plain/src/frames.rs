//! Pictures, frames and the text that shows them.

use raisedot::{ASCII_RAMP, Canvas, Cell, Frame, Picture, Rgb, Screen, one_column, topmost};

const RED: Rgb = Rgb { red: 200, green: 0, blue: 0 };
const FULL_RED: Rgb = Rgb { red: 255, green: 0, blue: 0 };
const BLUE: Rgb = Rgb { red: 0, green: 0, blue: 255 };
const GREY: Rgb = Rgb { red: 180, green: 180, blue: 180 };

/// A picture of one cell, white where the drawing has a `#`.
fn drawn(rows: [&str; 4]) -> Picture {
    let mut picture = Picture::new(2, 4, Rgb::BLACK);
    for y in 0..4 {
        for x in 0..2 {
            if rows[y].as_bytes()[x] == b'#' {
                picture.put(x as i32, y as i32, Rgb::WHITE);
            }
        }
    }
    picture
}

fn written(text: &str, ink: Option<Rgb>) -> Frame {
    let mut frame = Frame::new(3, 2);
    frame.write(0, 0, text, ink);
    frame
}

#[test]
fn a_picture_keeps_what_is_painted_on_it() {
    let mut picture = Picture::new(3, 2, RED);
    picture.put(2, 1, BLUE);
    picture.put(3, 0, BLUE);
    picture.put(-1, 1, BLUE);

    for y in 0..2 {
        for x in 0..3 {
            assert_eq!(picture.at(x, y), if (x, y) == (2, 1) { BLUE } else { RED });
        }
    }
    assert_eq!((picture.at(3, 0), picture.at(0, -1)), (Rgb::BLACK, Rgb::BLACK));
}

#[test]
fn an_average_is_of_light_and_not_of_stored_numbers() {
    let mut picture = Picture::new(2, 1, Rgb::BLACK);
    picture.put(0, 0, Rgb::WHITE);

    assert_eq!(picture.scaled(1, 1).at(0, 0), GREY);
}

#[test]
fn a_symmetric_picture_stays_so_in_another_size() {
    let mut picture = Picture::new(3, 1, Rgb::BLACK);
    picture.put(1, 0, Rgb::WHITE);

    let smaller = picture.scaled(2, 1);

    // A third of the light is on each side.
    assert_eq!([smaller.at(0, 0).red, smaller.at(1, 0).red], [147, 147]);
}

#[test]
fn enlarging_repeats_pixels() {
    let mut picture = Picture::new(2, 1, RED);
    picture.put(1, 0, BLUE);

    let large = picture.scaled(4, 2);

    assert_eq!([large.at(0, 0), large.at(1, 1), large.at(2, 0), large.at(3, 1)], [RED, RED, BLUE, BLUE]);
}

#[test]
fn a_cropped_picture_is_black_outside_the_whole() {
    let mut picture = Picture::new(2, 2, RED);
    picture.put(1, 1, BLUE);

    let part = picture.cropped(1, 1, 2, 1);

    assert_eq!((part.width(), part.height()), (2, 1));
    assert_eq!([part.at(0, 0), part.at(1, 0)], [BLUE, Rgb::BLACK]);
    assert_eq!(picture.cropped(i32::MAX, -1, 2, 2).at(1, 1), Rgb::BLACK);
}

#[test]
fn a_fitted_picture_keeps_its_shape() {
    let sizes = [((400, 300), (160, 160), (160, 120)), ((300, 400), (160, 160), (120, 160)), ((1000, 1), (100, 100), (100, 1)), ((0, 5), (9, 9), (0, 0)), ((5, 5), (0, 4), (0, 0))];
    for ((width, height), (most_width, most_height), size) in sizes {
        let fitted = Picture::new(width, height, RED).fitted(most_width, most_height);
        assert_eq!((fitted.width(), fitted.height()), size);
    }
}

#[test]
fn clear_pixels_show_what_is_behind() {
    let bytes = [9, 9, 9, 0, 255, 0, 0, 255];
    let Some(picture) = Picture::from_rgba(2, 1, &bytes, BLUE) else { panic!("enough bytes") };

    assert_eq!((picture.at(0, 0), picture.at(1, 0)), (BLUE, FULL_RED));
    assert!(Picture::from_rgba(2, 2, &bytes, BLUE).is_none());
}

#[test]
fn a_shape_that_a_block_character_has_is_shown_exactly() {
    let shapes = [
        (["##", "##", "..", ".."], '▀'),
        (["#.", "#.", "#.", "#."], '▌'),
        (["#.", "#.", "..", ".."], '▘'),
        ([".#", ".#", "..", ".."], '▝'),
        (["..", "..", "#.", "#."], '▖'),
        (["..", "..", ".#", ".#"], '▗'),
        (["#.", "#.", ".#", ".#"], '▚'),
        (["..", "..", "..", "##"], '▂'),
        (["..", "##", "##", "##"], '▆'),
    ];
    for (rows, symbol) in shapes {
        let cell = Frame::blocks(&drawn(rows)).at(0, 0);
        assert_eq!(cell, Cell { symbol, ink: Some(Rgb::WHITE), paper: Some(Rgb::BLACK) });
    }
}

#[test]
fn a_cell_that_sticks_out_repeats_the_edge() {
    let frame = Frame::blocks(&Picture::new(3, 5, RED));

    assert_eq!((frame.columns(), frame.rows()), (2, 2));
    assert_eq!(frame.at(1, 1), Cell { paper: Some(RED), ..Cell::EMPTY });
}

#[test]
fn light_becomes_as_many_dots() {
    let dots_of = |colour| Frame::dots(&Picture::new(2, 4, colour)).at(0, 0).symbol as u32 - 0x2800;

    // Half of the light: half of the dots.
    assert_eq!([Rgb::WHITE, GREY, FULL_RED].map(|colour| dots_of(colour).count_ones()), [8, 4, 8]);
    assert_eq!(Frame::dots(&Picture::new(2, 4, Rgb::BLACK)).at(0, 0).symbol, ' ');
    assert_eq!(Frame::dots(&Picture::new(2, 4, RED)).at(0, 0).ink, Some(FULL_RED));
}

#[test]
fn brighter_pixels_take_later_letters() {
    let symbol = |colour, ramp| Frame::ascii(&Picture::new(2, 4, colour), ramp).at(0, 0).symbol;

    assert_eq!([Rgb::BLACK, GREY, Rgb::WHITE].map(|colour| symbol(colour, ASCII_RAMP)), [' ', '=', '@']);
    assert_eq!([Rgb::BLACK, GREY, Rgb::WHITE].map(|colour| symbol(colour, "aäЯ")), ['a', 'ä', 'Я']);
    assert_eq!(symbol(Rgb::WHITE, ""), ' ');
}

#[test]
fn drawings_join_and_the_last_ink_wins() {
    let mut canvases = [Canvas::new(2, 1), Canvas::new(2, 1)];
    canvases[0].line((0, 0), (3, 0));
    canvases[1].line((0, 3), (1, 3));
    let mut frame = Frame::new(2, 1);

    frame.draw(&canvases[0], Some(RED));
    frame.draw(&canvases[1], None);

    assert_eq!(frame.at(0, 0), Cell { symbol: '⣉', ..Cell::EMPTY });
    assert_eq!(frame.at(1, 0), Cell { symbol: '⠉', ink: Some(RED), paper: None });
    assert_eq!([0, 1, 2].map(|column| topmost(&canvases, column, 0)), [Some(1), Some(0), None]);
}

#[test]
fn a_frame_is_pasted_where_it_fits() {
    let mut frame = written("abc", None);

    frame.paste(1, 1, &written("xyz", Some(RED)));

    assert_eq!(frame.render(), "abc\n \x1b[38;2;200;0;0mxy\x1b[0m\n");
}

#[test]
fn a_rule_gives_each_pixel_its_colour() {
    let picture = Picture::from_fn(3, 2, |x, y| Rgb::new(x as u8, y as u8, 7));
    assert_eq!((picture.width(), picture.height()), (3, 2));
    assert_eq!((picture.at(2, 0), picture.at(1, 1)), (Rgb::new(2, 0, 7), Rgb::new(1, 1, 7)));
}

#[test]
fn text_has_no_colours_and_no_commands() {
    assert_eq!(written("a\x07b", Some(RED)).text(), "a\u{fffd}b\n   \n");
}

#[test]
fn only_changed_cells_are_sent() {
    let mut screen = Screen::new();
    screen.show(written("abc", Some(RED)));

    let sent = screen.show(written("abd", Some(RED)));

    assert_eq!(sent, "\x1b[?2026h\x1b[1;3H\x1b[38;2;200;0;0md\x1b[0m\x1b[?2026l");
}

#[test]
fn what_follows_a_symbol_of_unknown_width_is_placed_anew() {
    assert!(Screen::new().show(written("\u{6e56}b", None)).contains("\u{6e56}\x1b[1;2Hb"));
    for known in ["\u{2580}\u{28ff}\u{e9}", "\u{2190}\u{25cf}\u{1fb00}"] {
        assert!(Screen::new().show(written(known, None)).contains(known));
    }
}

#[test]
fn a_row_with_a_symbol_of_unknown_width_is_sent_whole() {
    let mut screen = Screen::new();
    screen.show(written("a\u{6e56}c", None));

    let text = screen.show(written("abc", None));

    assert!(text.contains("\x1b[1;1Habc"));
    assert!(!text.contains("\x1b[2;"), "the other row has not changed");
}

#[test]
fn an_unchanged_frame_sends_nothing() {
    let mut screen = Screen::new();
    screen.show(written("a c", Some(RED)));

    // The ink of a space is not seen.
    let mut same = written("a c", Some(RED));
    same.put(1, 0, Cell { ink: Some(BLUE), ..Cell::EMPTY });

    assert_eq!(screen.show(same), "");
}

#[test]
fn a_forgotten_frame_is_sent_whole() {
    let mut screen = Screen::new();
    let whole = screen.show(written("abc", Some(RED)));

    screen.forget();

    assert_eq!(screen.show(written("abc", Some(RED))), whole);
}

#[test]
fn a_new_size_is_sent_whole() {
    let mut screen = Screen::new();
    screen.show(Frame::new(3, 2));

    let sent = screen.show(Frame::new(2, 1));

    assert_eq!(sent, "\x1b[?2026h\x1b[0m\x1b[2J\x1b[1;1H  \x1b[0m\x1b[?2026l");
}

#[test]
fn a_name_cannot_send_commands() {
    assert_eq!(written("\x1b[J", None).render(), "\u{fffd}[J\n   \n");
}

#[test]
fn text_of_one_column_stays() {
    for text in ["", "lake (2).jpg", "Größe–№3.obj", "озеро, ёлка.png", "Ωmega", "\\u{6e56}"] {
        assert_eq!(one_column(text), text);
    }
}

#[test]
fn characters_of_no_known_width_are_spelled() {
    let cases = [
        ("\u{6e56}.jpg", "\\u{6e56}.jpg"),
        ("e\u{301}", "e\\u{301}"),
        ("\x1b[2J\n", "\\u{1b}[2J\\u{a}"),
        ("\x7f\u{9b}\u{ad}", "\\u{7f}\\u{9b}\\u{ad}"),
        ("\u{1f600}\u{200b}", "\\u{1f600}\\u{200b}"),
    ];
    for (text, shown) in cases {
        assert_eq!(one_column(text), shown);
    }
}

#[test]
fn a_label_at_the_edge_never_places_half_a_wide_glyph() {
    let mut frame = Frame::new(4, 1);
    frame.write(2, 0, &one_column("\u{1f680}"), None);
    assert_eq!(frame.text(), "  \\u\n");
}
