//! ratatui's own functions against the canvas. `tools/compare-with-ratatui.sh` downloads the two source files, checks their
//! hashes, puts `line_points.rs` (the three functions of `line.rs`, cut out as they are) and `braille.rs` beside this
//! file, and runs it with the library's code as plain Rust.

mod braille;
mod line_points;

use line_points::for_each_line_point;
use raisedot::Canvas;
use std::collections::BTreeSet;

type Dot = (usize, usize);

fn main() {
    let small = compare_all_lines(14, 14);
    let random = compare_random_lines(20_000, 120);
    compare_symbols();
    println!("the same dots on {small} lines of a 14x14 grid and on {random} random lines, and the same 256 symbols");
}

fn compare_all_lines(width: usize, height: usize) -> usize {
    let mut canvas = canvas_for(width, height);
    let dots: Vec<Dot> = (0..width).flat_map(|x| (0..height).map(move |y| (x, y))).collect();
    for &start in &dots {
        for &end in &dots {
            compare_line(&mut canvas, start, end);
        }
    }
    dots.len() * dots.len()
}

fn compare_random_lines(count: usize, side: usize) -> usize {
    let mut canvas = canvas_for(side, side);
    let mut seed: u64 = 7;
    let mut below_side = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize % side
    };
    for _ in 0..count {
        let start = (below_side(), below_side());
        let end = (below_side(), below_side());
        compare_line(&mut canvas, start, end);
    }
    count
}

fn canvas_for(width: usize, height: usize) -> Canvas {
    Canvas::new(width.div_ceil(2) as u16, height.div_ceil(4) as u16)
}

fn compare_line(canvas: &mut Canvas, start: Dot, end: Dot) {
    canvas.clear();
    canvas.line((start.0 as i32, start.1 as i32), (end.0 as i32, end.1 as i32));
    let mut theirs = BTreeSet::new();
    for_each_line_point(start.0, start.1, end.0, end.1, |x, y| {
        theirs.insert((x as i32, y as i32));
    });
    for x in 0..canvas.width() {
        for y in 0..canvas.height() {
            assert_eq!(canvas.is_set(x, y), theirs.contains(&(x, y)), "({x}, {y}) of {start:?} to {end:?}");
        }
    }
}

/// ratatui's table is indexed by the bits of a cell in row-major order.
fn compare_symbols() {
    for (pattern, symbol) in braille::BRAILLE.into_iter().enumerate() {
        let mut canvas = Canvas::new(1, 1);
        for bit in (0..8).filter(|bit| pattern >> bit & 1 == 1) {
            canvas.set(bit % 2, bit / 2);
        }
        assert_eq!(canvas.render(), format!("{symbol}\n"), "pattern {pattern:#04x}");
    }
}
