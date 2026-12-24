//! Another program's lines, to compare ours with. It prints every line on a small canvas: its ends, and then the
//! canvas's rows with `|` between them. `tests/plain/src/expected.txt` is its output.
//!
//! `ratatui_line`, `low` and `high` are transcribed from ratatui (MIT, licence text in `LICENSE-ratatui`): the functions
//! `for_each_line_point`, `for_each_line_point_low` and `for_each_line_point_high` of `ratatui-widgets/src/canvas/line.rs`,
//! read at commit ad88481b0707067b4b245b9a2a784410608bbc4b of github.com/ratatui/ratatui. Here the dots are tuples and
//! `high` is `low` with the axes swapped, where ratatui writes it out. `tools/compare-with-ratatui.sh` compares the library
//! with the original functions.
//! `ratatui-braille.txt` is ratatui's `BRAILLE` table (`ratatui-core/src/symbols/braille.rs`, the same commit), as one line.
//! Copyright (c) 2016-2022 Florian Dehau, Copyright (c) 2023-2026 The Ratatui Developers. MIT License.

const COLUMNS: usize = 3;
const ROWS: usize = 2;

type Dot = (usize, usize);

fn main() {
    for start in dots(2 * COLUMNS, 4 * ROWS) {
        for end in dots(2 * COLUMNS, 4 * ROWS) {
            let mut lit = Vec::new();
            ratatui_line(start, end, |dot| lit.push(dot));
            println!("{} {} {} {} {}", start.0, start.1, end.0, end.1, picture(&lit));
        }
    }
}

fn dots(width: usize, height: usize) -> impl Iterator<Item = Dot> {
    (0..width).flat_map(move |x| (0..height).map(move |y| (x, y)))
}

fn picture(lit: &[Dot]) -> String {
    let row = |row| (0..COLUMNS).map(|column| symbol(lit, row, column)).collect::<String>();
    (0..ROWS).map(row).collect::<Vec<_>>().join("|")
}

/// The dots of a cell in the order of Unicode's dots 1 to 8, whose weights are the powers of two.
fn symbol(lit: &[Dot], row: usize, column: usize) -> char {
    const NUMBERED: [Dot; 8] = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)];
    let is_lit = |dot: &Dot| lit.contains(&(2 * column + dot.0, 4 * row + dot.1));
    let weights = NUMBERED.iter().enumerate().filter(|(_, dot)| is_lit(dot)).map(|(n, _)| 1 << n);
    char::from_u32(0x2800 + weights.sum::<u32>()).unwrap()
}

fn ratatui_line((x1, y1): Dot, (x2, y2): Dot, mut paint: impl FnMut(Dot)) {
    let dx = x2.abs_diff(x1);
    let dy = y2.abs_diff(y1);

    if dx == 0 {
        (y1.min(y2)..=y1.max(y2)).for_each(|y| paint((x1, y)));
    } else if dy == 0 {
        (x1.min(x2)..=x1.max(x2)).for_each(|x| paint((x, y1)));
    } else if dy < dx {
        if x1 > x2 { low((x2, y2), (x1, y1), paint) } else { low((x1, y1), (x2, y2), paint) }
    } else if y1 > y2 {
        high((x2, y2), (x1, y1), paint);
    } else {
        high((x1, y1), (x2, y2), paint);
    }
}

fn low((x1, y1): Dot, (x2, y2): Dot, mut paint: impl FnMut(Dot)) {
    let dx = (x2 - x1) as isize;
    let dy = (y2 as isize - y1 as isize).abs();
    let mut d = 2 * dy - dx;
    let mut y = y1;
    for x in x1..=x2 {
        paint((x, y));
        if d > 0 {
            y = if y1 > y2 { y.saturating_sub(1) } else { y.saturating_add(1) };
            d -= 2 * dx;
        }
        d += 2 * dy;
    }
}

fn high((x1, y1): Dot, (x2, y2): Dot, mut paint: impl FnMut(Dot)) {
    low((y1, x1), (y2, x2), |(y, x)| paint((x, y)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `segment` of `specs/Lib.antt`, in Rust.
    fn segment(start: Dot, end: Dot) -> Vec<Dot> {
        let width = end.0.abs_diff(start.0);
        let height = end.1.abs_diff(start.1);
        if height < width {
            return ascending(start.min(end), start.max(end));
        }
        let turned = |(x, y): Dot| (y, x);
        let (one, other) = (turned(start), turned(end));
        ascending(one.min(other), one.max(other)).into_iter().map(turned).collect()
    }

    fn ascending((a, b): Dot, (c, d): Dot) -> Vec<Dot> {
        let (long, short) = (c - a, d.abs_diff(b));
        let drift = |step: usize| (short * step + long.saturating_sub(1) / 2).checked_div(long).unwrap_or(0);
        (0..=long).map(|step| (a + step, if b <= d { b + drift(step) } else { b - drift(step) })).collect()
    }

    /// ratatui's `BRAILLE` (`ratatui-core/src/symbols/braille.rs` at the same commit, MIT) is indexed by the bits of a
    /// cell in row-major order. Its character for each of the 256 patterns is the one `symbol` spells.
    #[test]
    fn the_table_of_ratatui_is_ours_reordered() {
        let theirs: Vec<char> = include_str!("../ratatui-braille.txt").trim_end().chars().collect();
        assert_eq!(theirs.len(), 256);
        for (pattern, expected) in theirs.into_iter().enumerate() {
            let lit: Vec<Dot> = (0..8).filter(|bit| pattern >> bit & 1 == 1).map(|bit| (bit % 2, bit / 2)).collect();
            assert_eq!(symbol(&lit, 0, 0), expected, "pattern {pattern:#04x}");
        }
    }

    #[test]
    fn the_spec_has_the_dots_of_ratatui() {
        for start in dots(14, 14) {
            for end in dots(14, 14) {
                let mut theirs = Vec::new();
                ratatui_line(start, end, |dot| theirs.push(dot));
                let mut ours = segment(start, end);
                theirs.sort();
                ours.sort();
                assert_eq!(ours, theirs, "from {start:?} to {end:?}");
            }
        }
    }
}
