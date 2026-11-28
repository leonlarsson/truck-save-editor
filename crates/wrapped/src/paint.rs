//! A canvas to draw a slide on: flat shapes and set text on a pixel buffer.
//!
//! Everything is measured in hundredths of the picture's width (a slide is 100 wide), so a slide
//! is laid out once and drawn at any size. Text is set with the font's own kerning (rustybuzz
//! shapes it) and drawn from each glyph's outline, so it stays sharp at every size.

use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder, Tag};
use rustybuzz::{Face, UnicodeBuffer, Variation};
use tiny_skia::{
    FillRule, LineCap, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, Transform,
};

/// The one typeface, with every weight in one file (a variable font). Schibsted Grotesk, under
/// the SIL Open Font License (`assets/OFL.txt`).
const FONT: &[u8] = include_bytes!("../assets/SchibstedGrotesk.ttf");

/// A colour: red, green, blue, each 0 to 255. Slides are flat, so nothing needs more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour(pub u8, pub u8, pub u8);

/// How a run of text is set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// The font size (the em), in hundredths of the picture's width.
    pub size: f32,
    /// 400 is regular, 800 extra bold.
    pub weight: f32,
    /// Extra space between letters, as a share of the size (negative pulls them together).
    pub tracking: f32,
    /// The distance from one line to the next, as a share of the size.
    pub leading: f32,
    /// Digits all as wide as each other, so a number doesn't shift as it counts.
    pub has_even_digits: bool,
}

/// One glyph of a set line: which, and where its origin is from the line's start (in ems).
struct Placed {
    glyph: GlyphId,
    x: f32,
    y: f32,
}

/// A line of text, shaped: its glyphs and how wide it is (in ems).
struct Line {
    glyphs: Vec<Placed>,
    width: f32,
}

/// A line of text as it was set on a canvas: for checking a slide's layout afterwards.
#[derive(Clone, Debug, PartialEq)]
pub struct Ink {
    pub text: String,
    /// The line's left end and its width.
    pub x: f32,
    pub width: f32,
    /// The top and the bottom of its capital letters.
    pub top: f32,
    pub bottom: f32,
}

pub struct Canvas {
    pixmap: Pixmap,
    /// Pixels per hundredth of the width.
    unit: f32,
    /// Every line of text set so far.
    inks: Vec<Ink>,
}

impl Canvas {
    /// A canvas `width` pixels wide and `height_units` hundredths of that tall. `None` when the
    /// size is zero or too large to hold.
    pub fn new(width: u32, height_units: f32) -> Option<Canvas> {
        let unit = width as f32 / 100.0;
        let height = (height_units * unit).round() as u32;
        Some(Canvas {
            pixmap: Pixmap::new(width, height)?,
            unit,
            inks: Vec::new(),
        })
    }

    pub fn into_pixmap(self) -> Pixmap {
        self.pixmap
    }

    pub fn pixmap(&self) -> &Pixmap {
        &self.pixmap
    }

    /// Every line of text set on the canvas, in the order it was set.
    pub fn inks(&self) -> &[Ink] {
        &self.inks
    }

    pub fn fill(&mut self, colour: Colour) {
        self.pixmap.fill(solid(colour, 1.0));
    }

    pub fn rect(&mut self, x: f32, y: f32, width: f32, height: f32, colour: Colour, opacity: f32) {
        let unit = self.unit;
        // Only the part on the canvas: the rasteriser takes a rectangle that reaches past the
        // edge as a mistake (a map zoomed in has dots all round the picture).
        // On whole pixels, and at least one: a flat shape's edges stay sharp, a hairline stays
        // a line however small the picture, and the rasteriser never meets a sliver thinner
        // than a pixel (which it also takes as a mistake).
        let edge_x = self.pixmap.width() as f32;
        let edge_y = self.pixmap.height() as f32;
        let left = (x * unit).round();
        let top = (y * unit).round();
        let right = ((x + width) * unit).round().max(left + 1.0).min(edge_x);
        let bottom = ((y + height) * unit).round().max(top + 1.0).min(edge_y);
        let (left, top) = (left.max(0.0), top.max(0.0));
        if right <= left || bottom <= top {
            return;
        }
        let Some(rect) = Rect::from_ltrb(left, top, right, bottom) else {
            return;
        };
        self.pixmap
            .fill_rect(rect, &paint(colour, opacity), Transform::identity(), None);
    }

    pub fn circle(&mut self, x: f32, y: f32, radius: f32, colour: Colour, opacity: f32) {
        let unit = self.unit;
        if let Some(path) = PathBuilder::from_circle(x * unit, y * unit, radius * unit) {
            self.pixmap.fill_path(
                &path,
                &paint(colour, opacity),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }

    /// A circle's outline.
    pub fn ring(&mut self, x: f32, y: f32, radius: f32, width: f32, colour: Colour, opacity: f32) {
        let unit = self.unit;
        if let Some(path) = PathBuilder::from_circle(x * unit, y * unit, radius * unit) {
            self.stroke(&path, width, colour, opacity);
        }
    }

    /// Part of a circle's outline: clockwise from the top, `share` of the way round.
    pub fn arc(&mut self, centre: [f32; 2], radius: f32, share: f32, width: f32, colour: Colour) {
        let unit = self.unit;
        let mut builder = PathBuilder::new();
        // A run of short lines: at a slide's sizes nobody can tell it from a true arc.
        let steps = (share * 96.0).ceil().max(1.0) as usize;
        for step in 0..=steps {
            let angle = share * (step as f32 / steps as f32) * std::f32::consts::TAU;
            let x = (centre[0] + radius * angle.sin()) * unit;
            let y = (centre[1] - radius * angle.cos()) * unit;
            if step == 0 {
                builder.move_to(x, y);
            } else {
                builder.line_to(x, y);
            }
        }
        if let Some(path) = builder.finish() {
            self.stroke(&path, width, colour, 1.0);
        }
    }

    /// Straight lines, each from one point to another, all in one colour and width.
    pub fn lines(
        &mut self,
        lines: impl Iterator<Item = [[f32; 2]; 2]>,
        width: f32,
        colour: Colour,
        opacity: f32,
    ) {
        let unit = self.unit;
        let mut builder = PathBuilder::new();
        for [from, to] in lines {
            builder.move_to(from[0] * unit, from[1] * unit);
            builder.line_to(to[0] * unit, to[1] * unit);
        }
        if let Some(path) = builder.finish() {
            self.stroke(&path, width, colour, opacity);
        }
    }

    fn stroke(&mut self, path: &Path, width: f32, colour: Colour, opacity: f32) {
        let stroke = Stroke {
            // Thinner than a pixel, a line goes grey and patchy.
            width: (width * self.unit).max(1.0),
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        self.pixmap.stroke_path(
            path,
            &paint(colour, opacity),
            &stroke,
            Transform::identity(),
            None,
        );
    }

    /// Lays a picture of the canvas's own size over it.
    pub fn layer(&mut self, layer: &Pixmap, opacity: f32) {
        let paint = PixmapPaint {
            opacity,
            ..PixmapPaint::default()
        };
        self.pixmap
            .draw_pixmap(0, 0, layer.as_ref(), &paint, Transform::identity(), None);
    }

    /// Draws one line of text with its left end at `x` and its baseline at `y`.
    pub fn text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        style: TextStyle,
        colour: Colour,
        opacity: f32,
    ) {
        let Some(face) = face(style.weight) else {
            return;
        };
        let line = shape(&face, text, style);
        if !line.glyphs.is_empty() {
            self.inks.push(Ink {
                text: text.to_string(),
                x,
                width: line.width * style.size,
                // A capital stands about 0.72 em tall in this typeface.
                top: y - style.size * 0.72,
                bottom: y,
            });
        }
        let mut outline = Outline {
            builder: PathBuilder::new(),
            scale: style.size * self.unit / face.units_per_em() as f32,
            x: 0.0,
            y: y * self.unit,
        };
        for placed in &line.glyphs {
            outline.x = (x + placed.x * style.size) * self.unit;
            outline.y = (y - placed.y * style.size) * self.unit;
            face.outline_glyph(placed.glyph, &mut outline);
        }
        if let Some(path) = outline.builder.finish() {
            self.pixmap.fill_path(
                &path,
                &paint(colour, opacity),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
}

/// How wide a line of text sets, in hundredths of the picture's width.
pub fn text_width(text: &str, style: TextStyle) -> f32 {
    face(style.weight).map_or(0.0, |face| shape(&face, text, style).width * style.size)
}

/// Breaks text into lines no wider than `width`, at spaces. A word wider than a line gets a
/// line of its own and runs over: slides are written to fit, and cutting a word would read
/// worse than a long line.
pub fn wrap(text: &str, style: TextStyle, width: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let longer = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && text_width(&longer, style) > width {
            lines.push(std::mem::take(&mut line));
            line = word.to_string();
        } else {
            line = longer;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// The typeface at a weight. Reading the font again for each run of text costs little (it's a
/// table of offsets into the bytes built into the program), and keeps this free of shared state.
fn face(weight: f32) -> Option<Face<'static>> {
    let mut face = Face::from_slice(FONT, 0)?;
    face.set_variations(&[Variation {
        tag: Tag::from_bytes(b"wght"),
        value: weight,
    }]);
    Some(face)
}

fn shape(face: &Face, text: &str, style: TextStyle) -> Line {
    let mut buffer = UnicodeBuffer::new();
    // Numbers come grouped with no-break spaces in some languages; the font draws them all as
    // the plain space it has.
    let text = text.replace(['\u{a0}', '\u{202f}', '\u{2009}'], " ");
    buffer.push_str(&text);
    let shaped = rustybuzz::shape(face, &[], buffer);
    let em = face.units_per_em() as f32;
    let mut glyphs = Vec::with_capacity(shaped.len());
    let mut x = 0.0;
    // Even digits are made here, not asked of the font: its own feature for them also sets what
    // stands between digits (a comma, a full stop) as wide as a digit, and a number falls apart.
    // Every digit gets the widest digit's room, and stands in the middle of it.
    let digit_room = style
        .has_even_digits
        .then(|| {
            ('0'..='9')
                .filter_map(|digit| face.glyph_hor_advance(face.glyph_index(digit)?))
                .max()
        })
        .flatten();
    for (info, position) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
        // A glyph's cluster is where its character starts in the text.
        let is_digit = text
            .as_bytes()
            .get(info.cluster as usize)
            .is_some_and(u8::is_ascii_digit);
        let (advance, shift) = match digit_room {
            Some(room) if is_digit => {
                let room = i32::from(room);
                (room, (room - position.x_advance) / 2)
            }
            _ => (position.x_advance, 0),
        };
        glyphs.push(Placed {
            // A font holds at most 65,535 glyphs, so the id always fits.
            glyph: GlyphId(info.glyph_id as u16),
            x: x + (position.x_offset + shift) as f32 / em,
            y: position.y_offset as f32 / em,
        });
        x += advance as f32 / em + style.tracking;
    }
    // The tracking after the last letter isn't part of the line.
    let width = if glyphs.is_empty() {
        0.0
    } else {
        x - style.tracking
    };
    Line { glyphs, width }
}

/// Collects a glyph's outline into a path, scaled and moved to where the glyph stands. A font's
/// y axis points up and a picture's down, hence the minus.
struct Outline {
    builder: PathBuilder,
    scale: f32,
    x: f32,
    y: f32,
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.builder
            .move_to(self.x + x * self.scale, self.y - y * self.scale);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.builder
            .line_to(self.x + x * self.scale, self.y - y * self.scale);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.builder.quad_to(
            self.x + x1 * self.scale,
            self.y - y1 * self.scale,
            self.x + x * self.scale,
            self.y - y * self.scale,
        );
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.builder.cubic_to(
            self.x + x1 * self.scale,
            self.y - y1 * self.scale,
            self.x + x2 * self.scale,
            self.y - y2 * self.scale,
            self.x + x * self.scale,
            self.y - y * self.scale,
        );
    }

    fn close(&mut self) {
        self.builder.close();
    }
}

fn solid(colour: Colour, opacity: f32) -> tiny_skia::Color {
    let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
    tiny_skia::Color::from_rgba8(colour.0, colour.1, colour.2, alpha)
}

fn paint(colour: Colour, opacity: f32) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(solid(colour, opacity));
    paint.anti_alias = true;
    paint
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: TextStyle = TextStyle {
        size: 5.0,
        weight: 500.0,
        tracking: 0.0,
        leading: 1.3,
        has_even_digits: false,
    };

    #[test]
    fn heavier_and_larger_text_is_wider() {
        let regular = text_width("Longest haul", BODY);
        assert!(regular > 10.0 && regular < 40.0, "{regular}");
        let bold = TextStyle {
            weight: 800.0,
            ..BODY
        };
        assert!(text_width("Longest haul", bold) > regular);
        let large = TextStyle { size: 10.0, ..BODY };
        assert!((text_width("Longest haul", large) - regular * 2.0).abs() < 0.01);
    }

    #[test]
    fn wraps_at_spaces_and_keeps_every_word() {
        let text = "Three thousand kilometres with a trailer of cars";
        let lines = wrap(text, BODY, 40.0);
        assert!(lines.len() > 1);
        assert!(lines.iter().all(|line| text_width(line, BODY) <= 40.0));
        assert_eq!(lines.join(" "), text);
        // A word too wide for a line still gets one.
        assert_eq!(wrap("Kilometres", BODY, 5.0), ["Kilometres"]);
        assert!(wrap("  ", BODY, 40.0).is_empty());
    }

    #[test]
    fn what_stands_between_digits_keeps_its_own_width() {
        let even = TextStyle {
            has_even_digits: true,
            ..BODY
        };
        // A comma or a full stop is far narrower than a digit, with even digits or without.
        for separator in [",", "."] {
            let between = text_width(&format!("1{separator}1"), even) - text_width("11", even);
            assert!(
                between < text_width("1", even) * 0.7,
                "{separator}: {between}"
            );
        }
    }

    #[test]
    fn even_digits_are_all_one_width() {
        let style = TextStyle {
            has_even_digits: true,
            ..BODY
        };
        assert!((text_width("111", style) - text_width("888", style)).abs() < 0.001);
    }

    #[test]
    fn shapes_past_the_edge_are_cut_off_not_refused() {
        let mut canvas = Canvas::new(100, 50.0).expect("a small canvas");
        let white = Colour(255, 255, 255);
        // Wholly outside, on every side, and half outside.
        canvas.rect(-20.0, 10.0, 5.5, 5.5, white, 1.0);
        canvas.rect(120.0, 10.0, 5.5, 5.5, white, 1.0);
        canvas.rect(10.0, -20.0, 5.5, 5.5, white, 1.0);
        canvas.rect(10.0, 70.0, 5.5, 5.5, white, 1.0);
        canvas.rect(-2.3, -2.3, 5.5, 5.5, white, 1.0);
        // Thinner than a pixel, across a pixel's edge.
        canvas.rect(10.9, 10.9, 0.3, 0.3, white, 1.0);
        canvas.rect(20.95, 5.0, 0.1, 12.0, white, 1.0);
        canvas.circle(-1.0, 25.0, 3.0, white, 1.0);
        canvas.lines(
            [[[-10.0, -10.0], [110.0, 60.0]]].into_iter(),
            0.5,
            white,
            1.0,
        );
        let lit = canvas
            .pixmap()
            .pixels()
            .iter()
            .filter(|p| p.red() > 0)
            .count();
        assert!(lit > 0);
    }

    #[test]
    fn text_leaves_ink_on_the_canvas() {
        let mut canvas = Canvas::new(200, 50.0).expect("a small canvas");
        canvas.fill(Colour(0, 0, 0));
        canvas.text("Wrapped", 5.0, 20.0, BODY, Colour(255, 255, 255), 1.0);
        let lit = canvas
            .pixmap()
            .pixels()
            .iter()
            .filter(|pixel| pixel.red() > 128)
            .count();
        assert!(lit > 50, "{lit} bright pixels");
    }
}
