//! Pixels that others keep, against the way through a whole picture and against the definition of an average.

use raisedot::{Picture, PixelFormat, RawPixels, Rgb};

const BEHIND: Rgb = Rgb { red: 10, green: 200, blue: 90 };

/// Numbers that look random and are the same in every run.
struct Numbers(u32);

impl Numbers {
    fn below(&mut self, end: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) % end
    }
}

/// The same pixels as four bytes each, for `from_rgba`, and in another order with a gap after each row but the last. `order`
/// says which of red, green, blue and opacity each byte is; without the last, all pixels are opaque.
fn same_pixels(numbers: &mut Numbers, width: u16, height: u16, order: &[usize], gap: usize) -> (Vec<u8>, Vec<u8>) {
    let (mut rgba, mut raw) = (Vec::new(), Vec::new());
    for y in 0..height {
        for _ in 0..width {
            let mut pixel = [0; 4].map(|_: u8| numbers.below(256) as u8);
            if !order.contains(&3) {
                pixel[3] = 255;
            }
            raw.extend(order.iter().map(|&i| pixel[i]));
            rgba.extend_from_slice(&pixel);
        }
        if y + 1 < height {
            raw.resize(raw.len() + gap, 0xee);
        }
    }
    (rgba, raw)
}

fn colours(picture: &Picture) -> Vec<Rgb> {
    let mut all = Vec::new();
    for y in 0..picture.height() {
        for x in 0..picture.width() {
            all.push(picture.at(x, y));
        }
    }
    all
}

#[test]
fn a_stream_gives_the_picture_that_a_whole_copy_gives() {
    let mut numbers = Numbers(1);
    let formats: [(PixelFormat, &[usize]); 4] = [
        (PixelFormat::Rgb, &[0, 1, 2]),
        (PixelFormat::Bgr, &[2, 1, 0]),
        (PixelFormat::Rgba { behind: BEHIND }, &[0, 1, 2, 3]),
        (PixelFormat::Bgra { behind: BEHIND }, &[2, 1, 0, 3]),
    ];
    for round in 0..400 {
        let (format, order) = formats[round % 4];
        let (width, height) = (numbers.below(40) as u16, numbers.below(40) as u16);
        let gap = numbers.below(5) as usize;
        let (rgba, bytes) = same_pixels(&mut numbers, width, height, order, gap);
        let (most_width, most_height) = (numbers.below(50) as u16, numbers.below(50) as u16);

        let row_bytes = width as usize * format.bytes() + gap;
        let raw = match gap {
            0 => RawPixels::new(&bytes, width, height, format),
            _ => RawPixels::with_row_bytes(&bytes, width, height, row_bytes, format),
        };
        let Some(raw) = raw else { panic!("all bytes are there") };
        let small = raw.fitted(most_width, most_height);
        let Some(whole) = Picture::from_rgba(width, height, &rgba, BEHIND) else { panic!("all bytes are there") };
        let expected = whole.fitted(most_width, most_height);

        assert_eq!((small.width(), small.height()), (expected.width(), expected.height()));
        assert_eq!(colours(&small), colours(&expected));
    }
}

/// Worked out by hand, since the test above has the library on both sides.
#[test]
fn a_clear_pixel_is_laid_over_what_is_behind_and_then_averaged() {
    let one = |bytes: [u8; 4], format| {
        let Some(raw) = RawPixels::new(&bytes, 1, 1, format) else { panic!("all bytes are there") };
        raw.fitted(1, 1).at(0, 0)
    };
    let (black, blue) = (Rgb::BLACK, Rgb::new(0, 0, 255));
    assert_eq!(one([255, 0, 0, 128], PixelFormat::Rgba { behind: black }), Rgb::new(128, 0, 0));
    assert_eq!(one([255, 0, 0, 128], PixelFormat::Rgba { behind: blue }), Rgb::new(128, 0, 127));
    assert_eq!(one([50, 100, 200, 51], PixelFormat::Bgra { behind: black }), Rgb::new(40, 20, 10));

    // Half clear red over black is 128. Its average light with a black pixel is 128 * 128 / 2, stored as 90. The other way
    // round, 180 from 255 and 0, at three quarters, would be 135.
    let bytes = [255, 0, 0, 128, 0, 0, 0, 255];
    let Some(raw) = RawPixels::new(&bytes, 2, 1, PixelFormat::Rgba { behind: black }) else { panic!("all bytes are there") };
    assert_eq!(raw.fitted(1, 1).at(0, 0), Rgb::new(90, 0, 0));
}

#[test]
fn wrong_lengths_are_refused() {
    let bytes = [7; 28];
    let rgb = |count: usize, height, row_bytes| {
        RawPixels::with_row_bytes(&bytes[..count], 2, height, row_bytes, PixelFormat::Rgb).is_some()
    };

    // Two rows of 11 bytes, and 6 for the last one.
    assert!(rgb(28, 3, 11));
    assert!(!rgb(27, 3, 11));
    assert!(!rgb(28, 4, 11));
    assert!(!rgb(28, 3, 5));
    assert!(!rgb(28, 3, usize::MAX));
    assert!(RawPixels::with_row_bytes(&bytes, 2, 3, 11, PixelFormat::Bgra { behind: BEHIND }).is_none());

    assert!(RawPixels::new(&bytes[..18], 2, 3, PixelFormat::Rgb).is_some());
    assert!(RawPixels::new(&bytes[..17], 2, 3, PixelFormat::Rgb).is_none());
}

#[test]
fn no_pixels_need_no_bytes() {
    for (width, height) in [(1, 0), (0, 1), (0, 0)] {
        for row_bytes in [0, 1, usize::MAX] {
            let Some(raw) = RawPixels::with_row_bytes(&[], width, height, row_bytes, PixelFormat::Rgb) else {
                panic!("nothing is missing")
            };
            let picture = raw.fitted(3, 3);
            assert_eq!((picture.width(), picture.height()), (0, 0));
        }
    }
}

/// How much two stretches share.
fn shared(one: (u64, u64), other: (u64, u64)) -> u64 {
    one.1.min(other.1).saturating_sub(one.0.max(other.0))
}

#[test]
fn a_scaled_pixel_is_the_average_light_of_what_it_covers() {
    let mut numbers = Numbers(2);
    for _ in 0..200 {
        let (width, height) = (1 + numbers.below(12) as u16, 1 + numbers.below(12) as u16);
        let (new_width, new_height) = (1 + numbers.below(12) as u16, 1 + numbers.below(12) as u16);
        let (rgba, _) = same_pixels(&mut numbers, width, height, &[0, 1, 2], 0);
        let Some(picture) = Picture::from_rgba(width, height, &rgba, BEHIND) else { panic!("all bytes are there") };

        let scaled = picture.scaled(new_width, new_height);

        // Both pictures laid over a square of `width * new_width` by `height * new_height`.
        let (from, to) = ((new_width as u64, new_height as u64), (width as u64, height as u64));
        for y in 0..new_height as u64 {
            for x in 0..new_width as u64 {
                let mut light = [0; 3];
                for j in 0..height as u64 {
                    for i in 0..width as u64 {
                        let area = shared((x * to.0, (x + 1) * to.0), (i * from.0, (i + 1) * from.0))
                            * shared((y * to.1, (y + 1) * to.1), (j * from.1, (j + 1) * from.1));
                        let colour = picture.at(i as i32, j as i32);
                        for (sum, stored) in light.iter_mut().zip([colour.red, colour.green, colour.blue]) {
                            *sum += area * stored as u64 * stored as u64;
                        }
                    }
                }
                let [red, green, blue] = light.map(|sum| (sum / (to.0 * to.1)).isqrt() as u8);
                assert_eq!(scaled.at(x as i32, y as i32), Rgb { red, green, blue });
            }
        }
    }
}
