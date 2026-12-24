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

/// The same pixels as four bytes each, for `from_rgba`, and in another format with a gap after each row but the last.
fn same_pixels(numbers: &mut Numbers, width: u16, height: u16, format: PixelFormat, gap: usize) -> (Vec<u8>, Vec<u8>) {
    let (mut rgba, mut raw) = (Vec::new(), Vec::new());
    for y in 0..height {
        for _ in 0..width {
            let mut byte = || numbers.below(256) as u8;
            let (red, green, blue, opacity) = (byte(), byte(), byte(), byte());
            let (pixel, opacity) = match format {
                PixelFormat::Rgb => (vec![red, green, blue], 255),
                PixelFormat::Bgr => (vec![blue, green, red], 255),
                PixelFormat::Rgba { .. } => (vec![red, green, blue, opacity], opacity),
                PixelFormat::Bgra { .. } => (vec![blue, green, red, opacity], opacity),
            };
            raw.extend_from_slice(&pixel);
            rgba.extend_from_slice(&[red, green, blue, opacity]);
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
    let formats =
        [PixelFormat::Rgb, PixelFormat::Bgr, PixelFormat::Rgba { behind: BEHIND }, PixelFormat::Bgra { behind: BEHIND }];
    for round in 0..400 {
        let format = formats[round % 4];
        let (width, height) = (numbers.below(40) as u16, numbers.below(40) as u16);
        let gap = numbers.below(5) as usize;
        let (rgba, bytes) = same_pixels(&mut numbers, width, height, format, gap);
        let (most_width, most_height) = (numbers.below(50) as u16, numbers.below(50) as u16);

        let row_bytes = width as usize * format.bytes() + gap;
        let raw = RawPixels { bytes: &bytes, width, height, row_bytes, format };
        let Some(small) = raw.fitted(most_width, most_height) else { panic!("all bytes are there") };
        let Some(whole) = Picture::from_rgba(width, height, &rgba, BEHIND) else { panic!("all bytes are there") };
        let expected = whole.fitted(most_width, most_height);

        assert_eq!((small.width(), small.height()), (expected.width(), expected.height()));
        assert_eq!(colours(&small), colours(&expected));
    }
}

#[test]
fn a_stream_with_wrong_lengths_gives_no_picture() {
    let bytes = [7; 28];
    let raw = RawPixels { bytes: &bytes, width: 2, height: 3, row_bytes: 11, format: PixelFormat::Rgb };

    // Two rows of 11 bytes, and 6 for the last one.
    assert!(raw.fitted(2, 3).is_some());
    assert!(RawPixels { bytes: &bytes[..27], ..raw }.fitted(2, 3).is_none());
    assert!(RawPixels { height: 4, ..raw }.fitted(2, 3).is_none());
    assert!(RawPixels { row_bytes: 5, ..raw }.fitted(2, 3).is_none());
    assert!(RawPixels { row_bytes: usize::MAX, ..raw }.fitted(2, 3).is_none());
    assert!(RawPixels { format: PixelFormat::Bgra { behind: BEHIND }, ..raw }.fitted(2, 3).is_none());
    // However small the picture is to be.
    assert!(RawPixels { bytes: &[], ..raw }.fitted(0, 0).is_none());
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
        let (rgba, _) = same_pixels(&mut numbers, width, height, PixelFormat::Rgb, 0);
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
