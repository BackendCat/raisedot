//! Rust's dialect only. A line that leaves the canvas has the dots of the same line drawn on a canvas big enough to
//! hold it, cut at the edge.

use raisedot::Canvas;

const COLUMNS: u16 = 10;
const ROWS: u16 = 3;
const MARGIN: i32 = 20;

#[test]
fn cropping_moves_no_dot() {
    let mut seed: u64 = 7;
    let mut below = |limit: i64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 33) as i64 % limit) as i32
    };

    for _ in 0..20_000 {
        let start = (below(50) - 15, below(80) - 15);
        let end = (below(50) - 15, below(80) - 15);

        let mut big = Canvas::new(40, 40);
        big.line((start.0 + MARGIN, start.1 + MARGIN), (end.0 + MARGIN, end.1 + MARGIN));
        let mut small = Canvas::new(COLUMNS, ROWS);
        small.line(start, end);

        for x in -1..2 * COLUMNS as i32 + 1 {
            for y in -1..4 * ROWS as i32 + 1 {
                let inside = (0..2 * COLUMNS as i32).contains(&x) && (0..4 * ROWS as i32).contains(&y);
                assert_eq!(
                    small.is_set(x, y),
                    inside && big.is_set(x + MARGIN, y + MARGIN),
                    "{start:?} {end:?} {x} {y}"
                );
            }
        }
    }
}
