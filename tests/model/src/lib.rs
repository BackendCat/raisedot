//! Rust's dialect, where an overflow panics, so that the model needs no proof of its own.
//!
//! A plain model of `line`, which walks every step of the whole line, and the promises repeated by running them.

use raisedot::Canvas;

/// It has no clipping, so it is only for short lines.
fn walk(canvas: &mut Canvas, start: (i32, i32), end: (i32, i32)) {
    let (width, height) = (end.0 - start.0, end.1 - start.1);
    let steep = width.abs() <= height.abs();
    let (one, other) = if steep { ((start.1, start.0), (end.1, end.0)) } else { (start, end) };
    let (low, high) = if one.0 <= other.0 { (one, other) } else { (other, one) };

    let long = high.0 - low.0;
    for step in 0..long + 1 {
        // The nearest dot, found by trying them all. Of two that are as near, it takes the one passed first.
        let mut moved = 0;
        while 2 * ((high.1 - low.1).abs() * step - long * moved) > long {
            moved += 1;
        }
        let i = low.0 + step;
        let j = if low.1 <= high.1 { low.1 + moved } else { low.1 - moved };
        if steep { canvas.set(j, i) } else { canvas.set(i, j) }
    }
}

const ENDS: [(i32, i32); 7] = [(0, 0), (3, 7), (9, 2), (-4, 5), (12, -3), (5, 14), (-6, -6)];

#[test]
fn a_line_is_the_walk_cut_at_the_edge() {
    for start in ENDS {
        for end in ENDS {
            let mut drawn = Canvas::new(4, 2);
            let mut walked = Canvas::new(4, 2);
            drawn.line(start, end);
            walk(&mut walked, start, end);
            assert!(drawn.render() == walked.render());
        }
    }
}

#[test]
fn a_line_has_no_direction() {
    for start in ENDS {
        for end in ENDS {
            let mut there = Canvas::new(4, 2);
            let mut back = Canvas::new(4, 2);
            there.line(start, end);
            back.line(end, start);
            assert!(there.render() == back.render());
        }
    }
}

#[test]
fn each_dot_has_its_place_in_the_cell() {
    let symbols = ["⠁\n", "⠂\n", "⠄\n", "⡀\n", "⠈\n", "⠐\n", "⠠\n", "⢀\n"];
    for x in 0..2 {
        for y in 0..4 {
            let mut canvas = Canvas::new(1, 1);
            canvas.set(x, y);
            assert!(canvas.render() == symbols[(4 * x + y) as usize]);
        }
    }
}

#[test]
fn a_dot_past_the_right_edge_does_not_wrap() {
    let mut canvas = Canvas::new(2, 2);
    canvas.set(4, 0);
    canvas.set(-1, 4);
    assert!(canvas.render() == "⠀⠀\n⠀⠀\n");
}

#[test]
fn the_longest_line_crosses_a_small_canvas() {
    let mut canvas = Canvas::new(2, 1);
    canvas.line((i32::MIN, 1), (i32::MAX, 1));
    assert!(canvas.render() == "⠒⠒\n");
}

#[test]
fn an_empty_canvas_has_no_dots() {
    let mut no_columns = Canvas::new(0, 2);
    let mut no_rows = Canvas::new(2, 0);
    no_columns.line((-3, 0), (3, 5));
    no_rows.line((-3, 0), (3, 5));
    assert!(no_columns.render() == "\n\n");
    assert!(no_rows.render() == "");
}

/// Unicode's dots 1 to 8 as `(x, y)` in a cell: the left column down, the right column down, then the two low dots.
/// `tools/check-braille-names.py` checks this order against the names of the 256 characters.
const NUMBERED: [(i32, i32); 8] = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)];

fn pattern_text(pattern: u32) -> String {
    let mut text = String::new();
    text.push(char::from_u32(0x2800 + pattern).unwrap());
    text.push('\n');
    text
}

fn canvas_of(pattern: u32) -> Canvas {
    let mut canvas = Canvas::new(1, 1);
    for dot in 0..8 {
        if pattern >> dot & 1 == 1 {
            canvas.set(NUMBERED[dot as usize].0, NUMBERED[dot as usize].1);
        }
    }
    canvas
}

#[test]
fn each_of_the_256_patterns_spells_its_character() {
    for pattern in 0..256 {
        assert!(canvas_of(pattern).render() == pattern_text(pattern));
    }
}

#[test]
fn each_of_the_256_patterns_reads_back_dot_by_dot() {
    for pattern in 0..256 {
        let canvas = canvas_of(pattern);
        for dot in 0..8 {
            assert!(canvas.is_set(NUMBERED[dot as usize].0, NUMBERED[dot as usize].1) == (pattern >> dot & 1 == 1));
        }
    }
}

#[test]
fn unset_clears_its_dot_and_no_other() {
    for pattern in 0..256 {
        for dot in 0..8 {
            let mut canvas = canvas_of(pattern);
            canvas.unset(NUMBERED[dot as usize].0, NUMBERED[dot as usize].1);
            assert!(canvas.render() == pattern_text(pattern & !(1 << dot)));
        }
    }
}

#[test]
fn toggle_flips_its_dot_and_no_other_and_twice_is_nothing() {
    for pattern in 0..256 {
        for dot in 0..8 {
            let mut canvas = canvas_of(pattern);
            canvas.toggle(NUMBERED[dot as usize].0, NUMBERED[dot as usize].1);
            assert!(canvas.render() == pattern_text(pattern ^ (1 << dot)));
            canvas.toggle(NUMBERED[dot as usize].0, NUMBERED[dot as usize].1);
            assert!(canvas.render() == pattern_text(pattern));
        }
    }
}

#[test]
fn unset_and_toggle_off_the_canvas_do_nothing() {
    let mut canvas = Canvas::new(2, 2);
    canvas.line((0, 0), (3, 7));
    let before = canvas.render();
    for (x, y) in [(4, 0), (0, 8), (-1, 0), (0, -1), (i32::MIN, i32::MAX), (i32::MAX, i32::MIN)] {
        canvas.unset(x, y);
        canvas.toggle(x, y);
    }
    assert!(canvas.render() == before);
}

#[test]
fn clear_leaves_a_blank_canvas_of_the_same_size() {
    let mut canvas = Canvas::new(3, 2);
    canvas.line((0, 0), (5, 7));
    canvas.clear();
    assert!(canvas.render() == Canvas::new(3, 2).render());
    assert!(canvas.columns() == 3 && canvas.rows() == 2);
}

#[test]
fn merge_is_drawing_both() {
    for start in ENDS {
        for end in ENDS {
            let mut first = Canvas::new(4, 2);
            let mut second = Canvas::new(4, 2);
            let mut both = Canvas::new(4, 2);
            first.line(ENDS[1], ENDS[2]);
            second.line(start, end);
            both.line(ENDS[1], ENDS[2]);
            both.line(start, end);
            first.merge(&second);
            assert!(first.render() == both.render());
        }
    }
}

#[test]
fn merge_leaves_the_other_canvas_alone() {
    let mut first = Canvas::new(2, 1);
    let mut second = Canvas::new(2, 1);
    second.set(3, 3);
    first.merge(&second);
    assert!(second.render() == "⠀⢀\n");
    assert!(first.render() == second.render());
}

#[test]
fn merge_keeps_each_dot_in_its_place_for_any_two_sizes() {
    for (columns, rows) in [(1, 3), (3, 1), (2, 2), (4, 3), (0, 2)] {
        let mut canvas = Canvas::new(2, 2);
        canvas.line((0, 7), (3, 0));
        let mut drawn_twice = Canvas::new(2, 2);
        drawn_twice.line((0, 7), (3, 0));

        let mut other = Canvas::new(columns, rows);
        other.line((0, 0), (7, 11));
        for x in 0..other.width() {
            for y in 0..other.height() {
                if other.is_set(x, y) {
                    drawn_twice.set(x, y);
                }
            }
        }
        canvas.merge(&other);
        assert!(canvas.render() == drawn_twice.render());
    }
}

#[test]
fn the_width_and_the_height_count_dots() {
    let canvas = Canvas::new(3, 2);
    assert!(canvas.width() == 6 && canvas.height() == 8);
    let largest = Canvas::new(65535, 0);
    assert!(largest.width() == 131070 && largest.height() == 0);
}

#[test]
fn merging_with_a_canvas_without_cells_does_nothing() {
    let mut canvas = Canvas::new(0, 3);
    canvas.merge(&Canvas::new(0, 3));
    assert!(canvas.render() == "\n\n\n");
}
