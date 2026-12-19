//! Cry room volume control, rendered directly into the LCD's RGB565 buffer.
use core::fmt::Write;
use embedded_graphics::{
    framebuffer::{Framebuffer, buffer_size},
    pixelcolor::{
        Rgb565,
        raw::{BigEndian, RawU16},
    },
    prelude::*,
    primitives::{Arc, Line, PrimitiveStyle, Rectangle, Triangle},
};
use incised_text::{Ink, Style, faces::*};
use micromath::F32;

pub const WIDTH: usize = 240;
const HEIGHT: usize = 280;
pub type Frame =
    Framebuffer<Rgb565, RawU16, BigEndian, WIDTH, HEIGHT, { buffer_size::<Rgb565>(WIDTH, HEIGHT) }>;

const CENTER: Point = Point::new(120, 146);
pub const READOUT: Rectangle = Rectangle::new(Point::new(60, 113), Size::new(120, 56));
const WHITE: Rgb565 = Rgb565::new(30, 62, 31);
const TEAL: Rgb565 = Rgb565::new(7, 57, 25);
const CORAL: Rgb565 = Rgb565::new(31, 28, 12);
const TRACK: Rgb565 = Rgb565::new(4, 12, 8);
const GRAY: Rgb565 = Rgb565::new(12, 29, 17);

// Incised Text uses four coverage levels for anti-aliased glyphs.
#[derive(Clone, Copy, PartialEq)]
struct TextColor(Rgb565);

impl PixelColor for TextColor {
    type Raw = RawU16;
}

impl From<TextColor> for Rgb565 {
    fn from(color: TextColor) -> Self {
        color.0
    }
}

impl Ink for TextColor {
    fn shade(self, ground: Self, level: u8) -> Self {
        let blend = |fg: u8, bg: u8| (fg * level + bg * (3 - level)) / 3;
        Self(Rgb565::new(
            blend(self.0.r(), ground.0.r()),
            blend(self.0.g(), ground.0.g()),
            blend(self.0.b(), ground.0.b()),
        ))
    }
}

fn label(
    frame: &mut Frame,
    font: &incised_text::Face,
    text: &str,
    x: i32,
    baseline: i32,
    color: Rgb565,
) {
    let style = Style::centered(TextColor(color), TextColor(Rgb565::BLACK));
    font.draw(&mut frame.color_converted(), text, x, baseline, style)
        .unwrap();
}

fn readout(frame: &mut Frame, level: u8, muted: bool) {
    // Clear just the old digits, including when the digit count changes.
    for y in READOUT.rows() {
        let start = (y as usize * WIDTH + READOUT.top_left.x as usize) * 2;
        frame.data_mut()[start..start + READOUT.size.width as usize * 2].fill(0);
    }
    let mut digits = heapless::String::<3>::new();
    write!(digits, "{level}").unwrap();
    let color = if muted {
        Rgb565::new(22, 48, 25)
    } else {
        WHITE
    };
    let percent_x = if level == 100 {
        // Tighten the narrow leading 1 to fit all three digits inside the dial.
        let font = &POPPINS_SEMIBOLD_60_CLOCK;
        label(frame, font, "1", 70, 163, color);
        label(frame, font, "00", 117, 163, color);
        166
    } else {
        let font = &POPPINS_SEMIBOLD_67_NUMERIC;
        label(frame, font, &digits, 108, 166, color);
        108 + font.measure(&digits).advance / 2 + 12
    };
    label(
        frame,
        &POPPINS_SEMIBOLD_22_LATIN,
        "%",
        percent_x,
        163,
        color,
    );
}

fn radial(level: u8, radius: f32) -> Point {
    let angle = F32((135.0 + level as f32 * 2.7).to_radians());
    Point::new(
        (angle.cos() * radius).round().0 as i32,
        (angle.sin() * radius).round().0 as i32,
    )
}

// Repaint only the portion of the dial inside the requested window.
// A cross product tests which side of the moving radius each pixel lies on.
fn dial(frame: &mut Frame, area: Rectangle, level: u8, muted: bool) {
    let tip = radial(level, 87.0);
    let lit = if muted { GRAY } else { TEAL };
    for p in area.points() {
        let Point { x, y } = p - CENTER;
        let r2 = x * x + y * y;
        if !(80 * 80..94 * 94).contains(&r2) {
            continue;
        }
        let in_gap = y > x.abs();
        if in_gap && (x.abs() - 62).pow(2) + (y - 62).pow(2) > 42 {
            continue;
        }
        let before_tip = if (x < 0) != (level < 50) {
            x < 0
        } else {
            tip.x * y <= tip.y * x
        };
        let cap = (x - tip.x).pow(2) + (y - tip.y).pow(2) <= 42;
        let filled = level > 0 && (before_tip || cap || level == 100);
        let color = if filled { lit } else { TRACK };
        // Fade the outermost pixel on both edges without taking a square root.
        let edge = (r2 - 80 * 80).min(94 * 94 - r2);
        let color = if edge < 174 {
            TextColor(color)
                .shade(TextColor(Rgb565::BLACK), ((edge + 29) / 58) as u8)
                .0
        } else {
            color
        };
        frame.set_pixel(p, color);
    }
    for mark in (0..=100).step_by(10) {
        let end = CENTER + radial(mark, 74.0);
        if !area.contains(end) {
            continue;
        }
        let start = CENTER + radial(mark, if mark % 50 == 0 { 67.0 } else { 70.0 });
        let color = if mark <= level {
            lit
        } else {
            Rgb565::new(10, 24, 15)
        };
        Line::new(start, end)
            .into_styled(PrimitiveStyle::with_stroke(color, 2))
            .draw(frame)
            .unwrap();
    }
}

fn speaker(frame: &mut Frame, muted: bool) {
    let color = if muted { CORAL } else { TEAL };
    let fill = PrimitiveStyle::with_fill(color);
    let stroke = PrimitiveStyle::with_stroke(color, 3);
    Rectangle::new(Point::new(104, 201), Size::new(9, 13))
        .into_styled(fill)
        .draw(frame)
        .unwrap();
    Triangle::new(
        Point::new(105, 207),
        Point::new(118, 195),
        Point::new(118, 219),
    )
    .into_styled(fill)
    .draw(frame)
    .unwrap();
    if muted {
        for dy in [-5, 5] {
            Line::new(Point::new(125, 207 - dy), Point::new(135, 207 + dy))
                .into_styled(stroke)
                .draw(frame)
                .unwrap();
        }
    } else {
        for diameter in [20, 34] {
            Arc::with_center(Point::new(118, 207), diameter, (-38.0).deg(), 76.0.deg())
                .into_styled(stroke)
                .draw(frame)
                .unwrap();
        }
    }
    label(
        frame,
        &POPPINS_SEMIBOLD_18_ASCII,
        if muted { "Muted" } else { "Sound on" },
        120,
        248,
        color,
    );
}

pub fn draw(frame: &mut Frame, level: u8, muted: bool) {
    frame.data_mut().fill(0);
    label(
        frame,
        &POPPINS_SEMIBOLD_22_LATIN,
        "cry room",
        120,
        34,
        WHITE,
    );
    dial(frame, frame.bounding_box(), level, muted);
    readout(frame, level, muted);
    speaker(frame, muted);
}

/// One percentage point moves the tip about four pixels along the arc.
pub fn step(frame: &mut Frame, level: u8, muted: bool) -> Rectangle {
    let patch = Rectangle::with_center(CENTER + radial(level, 80.0), Size::new_equal(36));
    dial(frame, patch, level, muted);
    readout(frame, level, muted);
    patch
}
