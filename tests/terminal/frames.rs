//! Writes what `tests/terminal.py` sends to a terminal: frames, each as the text of `Screen::show` and as the cells that it has to
//! show then. Usage: terminal SEED COUNT [odd]. With `odd` some symbols are not one column wide.
//!
//! One line for each frame: columns, rows, the text's bytes in hexadecimal, and `symbol/ink/paper` for each cell.

use raisedot::{Cell, Frame, Rgb, Screen};

const PLAIN: [char; 20] = [
    ' ', ' ', 'a', 'Z', '~', '0', '\u{e9}', '\u{3a9}', '\u{416}', '\u{2026}', '\u{2588}', '\u{2580}', '\u{2500}', '\u{28ff}', '\u{2801}', '\x07',
    '\u{2192}', '\u{25cf}', '\u{25fc}', '\u{1fb00}',
];
/// Two columns, none, and marks that turn the direction or join others.
const ODD: [char; 8] = ['\u{6e56}', '\u{1f680}', '\u{301}', '\u{200b}', '\u{202e}', '\u{feff}', '\u{fe0f}', '\u{ff21}'];

struct Numbers(u32);

impl Numbers {
    fn below(&mut self, end: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) % end
    }

    fn colour(&mut self) -> Option<Rgb> {
        let mut channel = || [0, 9, 10, 99, 100, 255][self.below(6) as usize];
        let colour = Rgb::new(channel(), channel(), channel());
        if self.below(3) == 0 { None } else { Some(colour) }
    }

    fn cell(&mut self) -> Cell {
        Cell { symbol: PLAIN[self.below(20) as usize], ink: self.colour(), paper: self.colour() }
    }
}

fn copied(frame: &Frame) -> Frame {
    let mut copy = Frame::new(frame.columns(), frame.rows());
    copy.paste(0, 0, frame);
    copy
}

fn spelled(colour: Option<Rgb>) -> String {
    colour.map_or(String::from("-"), |it| format!("{}.{}.{}", it.red, it.green, it.blue))
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let mut numbers = Numbers(words[0].parse().unwrap());
    let has_odd = words.get(2).is_some_and(|word| word == "odd");
    let mut screen = Screen::new();
    let mut frame = Frame::new(20, 5);
    for _ in 0..words[1].parse().unwrap() {
        if numbers.below(8) == 0 {
            frame = Frame::new(4 + numbers.below(40) as u16, 1 + numbers.below(12) as u16);
        }
        let area = frame.columns() as u32 * frame.rows() as u32;
        let changes = [0, 1, 4, area][numbers.below(4) as usize];
        for _ in 0..changes {
            let mut cell = numbers.cell();
            let (column, row) = (numbers.below(frame.columns() as u32) as u16, numbers.below(frame.rows() as u32) as u16);
            // A symbol of two columns has no room in the last one, and two odd ones side by side can become one.
            let is_alone = !(column.saturating_sub(2)..column + 3).any(|near| ODD.contains(&frame.at(near, row).symbol));
            if has_odd && numbers.below(6) == 0 && column + 1 < frame.columns() && is_alone {
                cell.symbol = ODD[numbers.below(8) as usize];
            }
            frame.put(column, row, cell);
        }
        if numbers.below(10) == 0 {
            screen.forget();
        }

        let text = screen.show(copied(&frame));
        let bytes: String = text.bytes().map(|byte| format!("{byte:02x}")).collect();
        print!("{} {} {}.", frame.columns(), frame.rows(), bytes);
        for row in 0..frame.rows() {
            for column in 0..frame.columns() {
                let cell = frame.at(column, row);
                print!(" {:x}/{}/{}", cell.symbol as u32, spelled(cell.ink), spelled(cell.paper));
            }
        }
        println!();
    }
}
