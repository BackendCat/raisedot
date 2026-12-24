//! Rust's dialect only. The canvas's lines against `expected.txt`, the output of ratatui's own algorithm.

use raisedot::Canvas;

const COLUMNS: u16 = 3;
const ROWS: u16 = 2;

#[test]
fn every_line_of_a_small_canvas_is_ratatuis() {
    let mut compared = 0;
    for case in include_str!("expected.txt").lines() {
        let fields: Vec<&str> = case.split(' ').collect();
        let ends: Vec<i32> = fields[..4].iter().map(|end| end.parse().unwrap()).collect();

        let mut canvas = Canvas::new(COLUMNS, ROWS);
        canvas.line((ends[0], ends[1]), (ends[2], ends[3]));
        assert_eq!(canvas.render(), fields[4].replace('|', "\n") + "\n", "{case}");
        compared += 1;
    }
    assert_eq!(compared, (2 * COLUMNS * 4 * ROWS) as usize * (2 * COLUMNS * 4 * ROWS) as usize);
}
