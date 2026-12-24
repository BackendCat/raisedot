//! Each shape against its definition, tried on every dot in and around a small canvas.

use raisedot::Canvas;

const COLUMNS: u16 = 12;
const ROWS: u16 = 6;

type Dot = (i32, i32);

/// Repeatable numbers from `low` to `high`.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self, low: i32, high: i32) -> i32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        low + ((self.0 >> 33) % (high - low + 1) as u64) as i32
    }

    fn dot(&mut self) -> Dot {
        (self.next(-12, 36), self.next(-12, 36))
    }
}

fn assert_draws(draw: impl Fn(&mut Canvas), shape: impl Fn(i32, i32) -> bool, name: &str) {
    let mut canvas = Canvas::new(COLUMNS, ROWS);
    draw(&mut canvas);

    for y in 0..canvas.height() {
        for x in 0..canvas.width() {
            assert_eq!(canvas.is_set(x, y), shape(x, y), "{name} at {x} {y}\n{}", canvas.render());
        }
    }
}

/// The dots of a shape with a neighbour outside it.
fn outline(shape: impl Fn(i32, i32) -> bool) -> impl Fn(i32, i32) -> bool {
    move |x, y| shape(x, y) && !(shape(x - 1, y) && shape(x + 1, y) && shape(x, y - 1) && shape(x, y + 1))
}

fn rectangle(one: Dot, other: Dot) -> impl Fn(i32, i32) -> bool + Copy {
    move |x, y| {
        one.0.min(other.0) <= x && x <= one.0.max(other.0) && one.1.min(other.1) <= y && y <= one.1.max(other.1)
    }
}

fn oval(centre: Dot, radii: Dot) -> impl Fn(i32, i32) -> bool + Copy {
    move |x, y| {
        let part = |distance: i32, radius: i32| (2 * distance as i64).pow(2) * (2 * radius as i64 + 1).pow(2);
        radii.0 >= 0
            && radii.1 >= 0
            && part(x - centre.0, radii.1) + part(y - centre.1, radii.0)
                < (2 * radii.0 as i64 + 1).pow(2) * (2 * radii.1 as i64 + 1).pow(2)
    }
}

#[test]
fn a_rectangle_is_its_definition() {
    let mut numbers = Numbers(1);
    for _ in 0..2000 {
        let (one, other) = (numbers.dot(), numbers.dot());
        assert_draws(|canvas| canvas.fill_rectangle(one, other), rectangle(one, other), "fill");
        assert_draws(|canvas| canvas.rectangle(one, other), outline(rectangle(one, other)), "outline");
    }
}

#[test]
fn an_ellipse_is_its_definition() {
    let mut numbers = Numbers(2);
    for _ in 0..2000 {
        let centre = numbers.dot();
        let radii = (numbers.next(-1, 20), numbers.next(-1, 20));
        assert_draws(|canvas| canvas.fill_ellipse(centre, radii), oval(centre, radii), "fill");
        assert_draws(|canvas| canvas.ellipse(centre, radii), outline(oval(centre, radii)), "outline");
    }
}

#[test]
fn a_circle_is_as_wide_as_high() {
    let mut canvas = Canvas::new(8, 4);
    canvas.circle((7, 7), 7);

    for (x, y) in [(0, 7), (14, 7), (7, 0), (7, 14)] {
        assert!(canvas.is_set(x, y));
    }
    assert!(!canvas.is_set(15, 7) && !canvas.is_set(7, 15) && !canvas.is_set(7, 7));
}

#[test]
fn the_largest_shapes_return() {
    let mut canvas = Canvas::new(2, 1);
    canvas.fill_ellipse((i32::MIN, i32::MAX), (i32::MAX, i32::MAX));
    canvas.ellipse((i32::MAX, 0), (i32::MAX, 1));
    canvas.fill_rectangle((i32::MIN, i32::MIN), (i32::MAX, i32::MAX));
    canvas.fill_polygon(&[(i32::MIN, i32::MIN), (i32::MAX, i32::MIN), (i32::MIN, i32::MAX)]);
    canvas.cubic((i32::MIN, i32::MIN), (i32::MAX, i32::MAX), (i32::MIN, i32::MAX), (i32::MAX, i32::MIN));

    assert!(canvas.render() == "⣿⣿\n");
}

/// Whether the number of sides that cross the row `y` at `x` or to its left is odd.
fn is_enclosed(points: &[Dot], x: i32, y: i32) -> bool {
    let sides = (0..points.len()).filter(|&i| {
        let (from, to) = (points[i], points[(i + 1) % points.len()]);
        let (upper, lower) = if from.1 <= to.1 { (from, to) } else { (to, from) };
        let is_crossed = upper.1 <= y && y < lower.1;
        is_crossed && (x - upper.0) * (lower.1 - upper.1) >= (lower.0 - upper.0) * (y - upper.1)
    });
    sides.count() % 2 == 1
}

#[test]
fn a_filled_polygon_is_its_lines_and_what_they_enclose() {
    let mut numbers = Numbers(3);
    for round in 0..2000 {
        let points: Vec<Dot> = (0..round % 8).map(|_| numbers.dot()).collect();
        let mut lines = Canvas::new(COLUMNS, ROWS);
        for i in 0..points.len() {
            lines.line(points[i], points[(i + 1) % points.len()]);
        }

        assert_draws(|canvas| canvas.polygon(&points), |x, y| lines.is_set(x, y), "polygon");
        assert_draws(
            |canvas| canvas.fill_polygon(&points),
            |x, y| lines.is_set(x, y) || is_enclosed(&points, x, y),
            "fill",
        );
    }
}

#[test]
fn a_polyline_does_not_close() {
    let points = [(0, 0), (8, 0), (8, 8)];
    let mut lines = Canvas::new(COLUMNS, ROWS);
    lines.line(points[0], points[1]);
    lines.line(points[1], points[2]);

    assert_draws(|canvas| canvas.polyline(&points), |x, y| lines.is_set(x, y), "three points");
    assert_draws(|canvas| canvas.polyline(&points[..1]), |x, y| (x, y) == (0, 0), "one point");
    assert_draws(|canvas| canvas.polyline(&[]), |_, _| false, "no point");
}

fn cubic_at(controls: [Dot; 4], time: f64) -> (f64, f64) {
    let left = 1.0 - time;
    let weights = [left * left * left, 3.0 * left * left * time, 3.0 * left * time * time, time * time * time];
    let sum = |axis: fn(Dot) -> i32| (0..4).map(|i| weights[i] * axis(controls[i]) as f64).sum();
    (sum(|dot| dot.0), sum(|dot| dot.1))
}

/// Half a dot for each point that is rounded, half for the line between them, and a quarter for the bend that a line misses.
const NEAR: f64 = 1.25;

#[test]
fn a_curve_stays_near_the_exact_one_and_leaves_no_part_out() {
    let mut numbers = Numbers(4);
    for _ in 0..500 {
        let controls = [(); 4].map(|_| (numbers.next(0, 23), numbers.next(0, 23)));
        let mut canvas = Canvas::new(COLUMNS, ROWS);
        canvas.cubic(controls[0], controls[1], controls[2], controls[3]);

        let exact: Vec<(f64, f64)> = (0..=400).map(|i| cubic_at(controls, i as f64 / 400.0)).collect();
        let is_near = |(x, y): (f64, f64), dot: Dot| (x - dot.0 as f64).abs() < NEAR && (y - dot.1 as f64).abs() < NEAR;
        let dots: Vec<Dot> =
            (0..24 * 24).map(|i| (i % 24, i / 24)).filter(|&(x, y)| canvas.is_set(x, y)).collect();
        assert!(dots.iter().all(|&dot| exact.iter().any(|&place| is_near(place, dot))), "{controls:?}");
        assert!(exact.iter().all(|&place| dots.iter().any(|&dot| is_near(place, dot))), "{controls:?}");
    }
}

#[test]
fn a_quadratic_is_the_cubic_with_the_same_points() {
    let mut numbers = Numbers(5);
    for _ in 0..500 {
        // In threes, so that the cubic's own controls are whole.
        let [start, control, end] = [(); 3].map(|_| (3 * numbers.next(0, 7), 3 * numbers.next(0, 7)));
        let between = |one: Dot, two: Dot| ((one.0 + 2 * two.0) / 3, (one.1 + 2 * two.1) / 3);

        let mut cubic = Canvas::new(COLUMNS, ROWS);
        cubic.cubic(start, between(start, control), between(end, control), end);

        assert_draws(|canvas| canvas.quadratic(start, control, end), |x, y| cubic.is_set(x, y), "quadratic");
    }
}

#[test]
fn the_largest_radii_draw_what_they_should() {
    let mut canvas = Canvas::new(COLUMNS, ROWS);
    canvas.circle((-i32::MAX + 2, 1), i32::MAX);

    // So near, a circle of this size is a straight line.
    for y in 0..canvas.height() {
        for x in 0..canvas.width() {
            assert_eq!(canvas.is_set(x, y), x == 2, "{x} {y}");
        }
    }
}

#[test]
fn a_row_that_is_not_there_adds_nothing() {
    let mut text = String::new();

    Canvas::new(3, 1).push_row(1, &mut text);

    assert_eq!(text, "");
}
