//! The story: slides, each a flat poster (one colour field, one statement, one graphic), and how
//! a slide is drawn at a moment of its time.
//!
//! A slide is data: a theme, a small label, and blocks from top to bottom. Whoever builds the
//! story (the app, with its own words in the player's language) fills in every string, so this
//! crate holds no wording and formats no numbers, except to count a figure up to its value.
//!
//! Sizes are hundredths of the slide's width, and a slide is 9:16.

use std::collections::HashMap;

use tiny_skia::Pixmap;

use crate::line_break;
use crate::paint::{Canvas, Colour, Ink, TextStyle, text_width, wrap};
use crate::roads::{Roads, Step};

/// A slide's height: 16:9 of its width of 100.
pub const HEIGHT: f32 = 1600.0 / 9.0;
const SIDE: f32 = 7.5;
const TOP: f32 = 11.0;
const BOTTOM: f32 = 8.0;
const INNER: f32 = 100.0 - 2.0 * SIDE;

/// The colours a story is drawn in. Everything else on a slide (quieter text, hairlines, the
/// map's roads not driven) is mixed from these, so a story stays of a piece whatever they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colours {
    /// The dark slides' ground, and the ink on light ones.
    pub dark: Colour,
    /// The light slides' ground, and the ink on dark ones.
    pub light: Colour,
    /// The one colour that points: figures, driven roads, the slides that are all of it.
    pub accent: Colour,
    /// The fines slide's ground.
    pub alert: Colour,
}

impl Default for Colours {
    fn default() -> Self {
        Colours {
            dark: Colour(11, 11, 11),
            light: Colour(245, 244, 240),
            accent: Colour(246, 182, 42),
            alert: Colour(216, 57, 43),
        }
    }
}

impl Colours {
    /// A grey between dark and light: `share` of the way to light.
    fn grey(&self, share: f32) -> Colour {
        mix(self.dark, self.light, share)
    }

    /// The accent as it's used to point on the dark ground (a figure, a driven road): itself
    /// where it stands out there, else moved towards the ink until it does. An accent chosen for
    /// a dark story is too pale to draw with on a light one (amber on white), and the other
    /// way round.
    fn pointing(&self) -> Colour {
        let mut colour = self.accent;
        for step in 1..=6 {
            if contrast(self.dark, colour) >= 2.6 {
                break;
            }
            colour = mix(self.accent, self.light, step as f32 * 0.12);
        }
        colour
    }

    /// The ink for a ground of any colour: light where light reads well enough (a strong red, a
    /// deep blue: light on a saturated colour looks right long before the numbers say it's the
    /// better of the two), dark on anything brighter.
    fn ink_on(&self, ground: Colour) -> Colour {
        if contrast(ground, self.light) >= 3.0 {
            self.light
        } else {
            self.dark
        }
    }
}

/// A colour `share` of the way from one to another.
fn mix(from: Colour, to: Colour, share: f32) -> Colour {
    let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * share).round() as u8;
    Colour(
        channel(from.0, to.0),
        channel(from.1, to.1),
        channel(from.2, to.2),
    )
}

/// How light a colour looks, 0 to 1 (the usual weighting of red, green and blue).
fn lightness(colour: Colour) -> f32 {
    let channel = |value: u8| (value as f32 / 255.0).powf(2.2);
    0.2126 * channel(colour.0) + 0.7152 * channel(colour.1) + 0.0722 * channel(colour.2)
}

/// How well two colours tell apart, 1 (not at all) to 21 (black on white).
fn contrast(a: Colour, b: Colour) -> f32 {
    let (a, b) = (lightness(a), lightness(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// How long the cover takes to replay the trips, and how long each trip is in flight (a share
/// of that), by its length.
const REPLAY_SECONDS: f32 = 16.0;
const TRIPS_START_WITHIN: f32 = 0.8;
const REST_ARRIVES_AT: f32 = 0.88;

/// A slide's colours: which of the story's it's made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    /// Dark ground, light ink, the accent for what it points at.
    Black,
    /// All accent.
    Amber,
    /// Light ground, dark ink.
    White,
    /// All alert.
    Red,
}

/// What a slide is about: for choosing which slides a story has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SlideKind {
    Cover,
    Distance,
    Trucks,
    Time,
    Cargo,
    Borders,
    LongestHaul,
    Fines,
    OnTheWay,
    Business,
    DriverClass,
    Card,
}

struct Palette {
    ground: Colour,
    ink: Colour,
    /// Secondary text.
    soft: Colour,
    /// The one thing a slide points at.
    mark: Colour,
    hairline: Colour,
}

impl Theme {
    fn palette(self, colours: &Colours) -> Palette {
        // A slide that is all of one colour takes whichever ink reads on it.
        let filled = |ground: Colour, soft: f32, hairline: f32| {
            let ink = colours.ink_on(ground);
            Palette {
                ground,
                ink,
                soft: mix(ground, ink, soft),
                mark: ink,
                hairline: mix(ground, ink, hairline),
            }
        };
        match self {
            Theme::Black => Palette {
                ground: colours.dark,
                ink: colours.light,
                soft: colours.grey(0.61),
                mark: colours.pointing(),
                hairline: colours.grey(0.14),
            },
            Theme::Amber => filled(colours.accent, 0.62, 0.25),
            Theme::White => Palette {
                ground: colours.light,
                ink: colours.dark,
                soft: colours.grey(0.42),
                mark: colours.accent,
                hairline: colours.grey(0.865),
            },
            Theme::Red => filled(colours.alert, 0.78, 0.3),
        }
    }
}

/// What a map block shows.
#[derive(Clone, Debug, PartialEq)]
pub enum MapView {
    /// The career replayed: each trip runs along its roads, oldest first, and the roads no trip
    /// explains arrive at the end.
    Replay,
    /// Every driven road, still.
    Whole,
    /// One journey between two named places (on the roads' grid), over the driven roads.
    Journey {
        from: [f32; 2],
        from_name: String,
        to: [f32; 2],
        to_name: String,
    },
}

/// A row of a stack: a name, its amount as text, and how much of the stack's height it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct StackRow {
    pub name: String,
    pub amount: String,
    pub weight: f32,
}

/// A tile of the closing card: a figure and what it counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub figure: String,
    pub caption: String,
    /// A name rather than a number: smaller, and in the mark colour.
    pub is_name: bool,
}

/// One thing on a slide. Blocks stack from the top; after a `Push`, they sit at the bottom.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// A sentence at reading size.
    Lead(String),
    /// A quieter sentence.
    Small(String),
    /// A sentence at the small size, but not quiet.
    Note(String),
    /// A statement, large.
    Headline(String),
    /// A number that counts up to its value, with text before and after it (a currency sign, a
    /// unit). `size` is the font size.
    Figure {
        before: String,
        value: i64,
        after: String,
        size: f32,
        is_marked: bool,
    },
    /// A name set as large as a figure (a save's name, a driver class), on as many lines as it
    /// needs.
    Title {
        text: String,
        size: f32,
        is_marked: bool,
    },
    /// Empty space.
    Gap(f32),
    /// Everything after this sits at the bottom of the slide.
    Push,
    /// The map, as wide as the slide and `height` tall.
    Map { view: MapView, height: f32 },
    /// A globe with a line round it once per lap: for a distance in laps of the Earth.
    Laps(f32),
    /// Three lights in a row, the middle one lit.
    Lights,
    /// Blocks piled up, each as tall as its share. Takes the room that's left.
    Stack(Vec<StackRow>),
    /// A ranking where the type's size is the chart: first largest. A name and its amount.
    Ranking(Vec<(String, String)>),
    /// Plain rows of three: how often, what, how much.
    Table(Vec<[String; 3]>),
    /// A big figure with a line under it saying what it is.
    Facts(Vec<(String, String)>),
    /// A small heading, a name, and a line about it.
    Pairs(Vec<[String; 3]>),
    /// The closing card's figures, two to a row.
    Tiles(Vec<Tile>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Slide {
    pub kind: SlideKind,
    pub theme: Theme,
    /// The small line at the top.
    pub label: String,
    /// A second small line at the top's right end, in the mark colour.
    pub label_right: Option<String>,
    pub blocks: Vec<Block>,
    /// Two small lines at the slide's foot, in its margin: whose story it is at the left, and
    /// what made the picture at the right.
    pub foot_left: Option<String>,
    pub foot_right: Option<String>,
    /// How long the slide stays up.
    pub seconds: f32,
}

/// A whole story, ready to draw.
#[derive(Clone, Debug, PartialEq)]
pub struct Story {
    pub slides: Vec<Slide>,
    pub roads: Roads,
    /// The home garage's city, on the roads' grid, and its name: marked on the map.
    pub home: Option<([f32; 2], String)>,
    /// What goes between a figure's thousands as it counts ("," or a space).
    pub thousands: String,
    pub colours: Colours,
}

impl Story {
    pub fn seconds(&self) -> f32 {
        self.slides.iter().map(|slide| slide.seconds).sum()
    }

    /// Which slide is up at a moment of the story, and how far into it.
    pub fn at(&self, seconds: f32) -> (usize, f32) {
        let mut left = seconds.max(0.0);
        for (index, slide) in self.slides.iter().enumerate() {
            if left < slide.seconds {
                return (index, left);
            }
            left -= slide.seconds;
        }
        let last = self.slides.len().saturating_sub(1);
        (last, self.slides.last().map_or(0.0, |slide| slide.seconds))
    }
}

/// A whole number with its thousands apart: 84312 with a space gives "84 312".
pub fn grouped(value: i64, separator: &str) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut text = String::new();
    if value < 0 {
        text.push('-');
    }
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push_str(separator);
        }
        text.push(digit);
    }
    text
}

/// The largest size up to `largest` at which a figure fits the slide's width on one line.
pub fn fitting_size(text: &str, largest: f32) -> f32 {
    fitting(text_width(text, figure_style(largest)), largest)
}

/// The largest size up to `largest` at which a title's longest word fits the slide's width (a
/// title may take several lines).
pub fn fitting_title_size(text: &str, largest: f32) -> f32 {
    let widest = line_break::pieces(text)
        .into_iter()
        .map(|piece| text_width(piece.text, figure_style(largest)))
        .fold(0.0, f32::max);
    fitting(widest, largest)
}

fn fitting(widest: f32, largest: f32) -> f32 {
    // A little inside the margin: heavy letters overhang their boxes.
    let room = INNER - 1.0;
    if widest > room {
        largest * room / widest
    } else {
        largest
    }
}

const LABEL: TextStyle = style(3.5, 600.0, 0.0, 1.4);
const FOOTER: TextStyle = style(2.8, 500.0, 0.0, 1.0);
const LEAD: TextStyle = style(6.4, 600.0, -0.01, 1.18);
const SMALL: TextStyle = style(4.6, 500.0, 0.0, 1.3);
const HEADLINE: TextStyle = style(10.5, 800.0, -0.03, 0.98);

const fn style(size: f32, weight: f32, tracking: f32, leading: f32) -> TextStyle {
    TextStyle {
        size,
        weight,
        tracking,
        leading,
        has_even_digits: false,
    }
}

const fn figure_style(size: f32) -> TextStyle {
    TextStyle {
        size,
        weight: 800.0,
        tracking: -0.045,
        leading: 0.88,
        has_even_digits: true,
    }
}

/// The style at a smaller size, if that's what it takes for the text to fit `room` on one line.
/// For what can't wrap and is as long as the save makes it: a city's name, a truck's, an amount.
fn fitted(text: &str, style: TextStyle, room: f32) -> TextStyle {
    let wide = text_width(text, style);
    if wide <= room || wide <= 0.0 {
        return style;
    }
    TextStyle {
        size: style.size * room / wide,
        ..style
    }
}

/// How far text that's too long may shrink before it's cut instead: smaller than this beside
/// its neighbours, it stops reading as the same kind of thing.
const SMALLEST_SHARE: f32 = 0.7;
const ELLIPSIS: &str = "…";
/// The most lines a kind of text takes: more is cut, with an ellipsis. The story's own
/// sentences stay well under these in every language (a test checks); they're for what a save
/// or a mod can make longer than anyone planned.
const LEAD_LINES: usize = 5;
const SMALL_LINES: usize = 4;
const HEADLINE_LINES: usize = 3;
const CAPTION_LINES: usize = 2;
const TITLE_LINES: usize = 2;

/// The start of a text, as much as fits `room` with an ellipsis after it.
fn cut(text: &str, style: TextStyle, room: f32) -> String {
    let mut kept = text.to_string();
    while kept.pop().is_some() {
        let shorter = format!("{}{ELLIPSIS}", kept.trim_end());
        if text_width(&shorter, style) <= room {
            return shorter;
        }
    }
    ELLIPSIS.to_string()
}

/// One line that fits `room`: as it is, else smaller, else (smaller and) cut. For names, which
/// are as long as the save or the game makes them and can't wrap where they stand.
fn one_line(text: &str, style: TextStyle, room: f32) -> (String, TextStyle) {
    one_line_down_to(text, style, room, SMALLEST_SHARE)
}

/// `one_line`, shrinking as far as `share` of the size before cutting: for a name that stands
/// alone, where smaller reads better than cut.
fn one_line_down_to(text: &str, style: TextStyle, room: f32, share: f32) -> (String, TextStyle) {
    let fitting = fitted(text, style, room);
    if fitting.size >= style.size * share {
        return (text.to_string(), fitting);
    }
    let smallest = TextStyle {
        size: style.size * share,
        ..style
    };
    (cut(text, smallest, room), smallest)
}

/// A paragraph set in the slide's width: its lines, and the style they're set in. A word wider
/// than a line makes the whole paragraph smaller (and is cut if that isn't enough); lines past
/// `most` are dropped, and the last one kept ends in an ellipsis.
fn set(text: &str, style: TextStyle, most: usize) -> (Vec<String>, TextStyle) {
    let pieces = line_break::pieces(text);
    let widest = pieces
        .iter()
        .map(|piece| text_width(piece.text, style))
        .fold(0.0, f32::max);
    let mut style = style;
    if widest > INNER {
        style.size *= (INNER / widest).max(SMALLEST_SHARE);
    }
    // A piece still too wide is cut; the cut pieces borrow from these strings.
    let fitted: Vec<String> = pieces
        .iter()
        .map(|piece| {
            if text_width(piece.text, style) > INNER {
                cut(piece.text, style, INNER)
            } else {
                piece.text.to_string()
            }
        })
        .collect();
    let fitted: Vec<line_break::Piece> = pieces
        .iter()
        .zip(&fitted)
        .map(|(piece, text)| line_break::Piece {
            text,
            follows_space: piece.follows_space,
        })
        .collect();
    let mut lines = wrap(&line_break::join(&fitted), style, INNER);
    if lines.len() > most {
        lines.truncate(most);
        if let Some(last) = lines.last_mut() {
            let ended = format!("{last}{ELLIPSIS}");
            *last = if text_width(&ended, style) <= INNER {
                ended
            } else {
                cut(last, style, INNER)
            };
        }
    }
    (lines, style)
}

/// A title set in the slide's width: on up to two lines, smaller if that's what it takes, and
/// cut when even half its size isn't enough.
fn set_title(text: &str, size: f32) -> (Vec<String>, TextStyle) {
    for step in 0..=5 {
        let smaller = figure_style(size * (1.0 - 0.1 * step as f32));
        let (lines, style) = set(text, smaller, usize::MAX);
        if lines.len() <= TITLE_LINES {
            return (lines, style);
        }
    }
    set(text, figure_style(size * 0.5), TITLE_LINES)
}

fn set_height((lines, style): &(Vec<String>, TextStyle)) -> f32 {
    lines.len() as f32 * style.size * style.leading
}

/// Where a line's baseline is below the top of its line box. The font's letters stand about
/// 0.95 em above the baseline and hang 0.25 below; the leading's extra (or missing) space is
/// shared above and below.
fn baseline(style: TextStyle) -> f32 {
    style.size * ((style.leading - 1.2) / 2.0 + 0.95)
}

/// The space above a block.
fn space_above(block: &Block) -> f32 {
    match block {
        Block::Lead(_) | Block::Small(_) | Block::Note(_) => 2.8,
        Block::Headline(_) => 0.0,
        Block::Figure { .. } | Block::Title { .. } => 2.0,
        Block::Gap(_) | Block::Push | Block::Map { .. } => 0.0,
        Block::Laps(_) | Block::Lights => 4.0,
        Block::Stack(_) => 6.0,
        Block::Ranking(_) | Block::Table(_) | Block::Facts(_) | Block::Pairs(_) => 5.0,
        Block::Tiles(_) => 4.0,
    }
}

const RANK_SIZES: [f32; 6] = [15.0, 11.5, 9.5, 8.0, 7.0, 6.2];
const HAIR: f32 = 0.35;

fn rank_height(index: usize) -> f32 {
    RANK_SIZES[index.min(RANK_SIZES.len() - 1)] * 1.08 + 2.4 + HAIR
}

const FACT_FIGURE: TextStyle = figure_style(11.0);
const FACT_LINE: TextStyle = style(4.2, 500.0, 0.0, 1.4);
const PAIR_HEADING: TextStyle = style(3.5, 600.0, 0.0, 1.4);
const PAIR_NAME: TextStyle = style(7.4, 800.0, -0.03, 1.05);
const PAIR_LINE: TextStyle = style(4.4, 500.0, 0.0, 1.4);
const TABLE: TextStyle = style(4.6, 600.0, 0.0, 1.5);
const TILE_FIGURE: TextStyle = figure_style(8.2);
const TILE_NAME: TextStyle = style(6.2, 800.0, -0.03, 1.2);
const TILE_CAPTION: TextStyle = style(3.4, 500.0, 0.0, 1.4);

fn lines_height(text: &str, style: TextStyle, most: usize) -> f32 {
    set_height(&set(text, style, most))
}

/// The least room a block that takes what's left needs, to be itself.
fn least_height(block: &Block) -> f32 {
    match block {
        Block::Stack(rows) => {
            rows.len() as f32 * STACK_ROW + rows.len().saturating_sub(1) as f32 * STACK_GAP
        }
        Block::Laps(_) => 30.0,
        Block::Lights => 22.0,
        _ => 0.0,
    }
}

/// A stack's row at its lowest (room for its text), and the space between rows.
const STACK_ROW: f32 = 8.0;
const STACK_GAP: f32 = 1.0;

/// How tall a block is, or `None` for one that takes the room that's left.
fn height(block: &Block) -> Option<f32> {
    Some(match block {
        Block::Lead(text) => lines_height(text, LEAD, LEAD_LINES),
        Block::Small(text) | Block::Note(text) => lines_height(text, SMALL, SMALL_LINES),
        Block::Headline(text) => lines_height(text, HEADLINE, HEADLINE_LINES),
        Block::Figure { size, .. } => size * figure_style(*size).leading,
        Block::Title { text, size, .. } => set_height(&set_title(text, *size)),
        Block::Gap(space) => *space,
        Block::Push => 0.0,
        Block::Map { height, .. } => *height,
        Block::Laps(_) | Block::Lights | Block::Stack(_) => return None,
        Block::Ranking(rows) => (0..rows.len()).map(rank_height).sum(),
        Block::Table(rows) => rows.len() as f32 * (TABLE.size * TABLE.leading + 5.2 + HAIR),
        Block::Facts(facts) => facts
            .iter()
            .map(|(_, line)| {
                HAIR + 3.0 + FACT_FIGURE.size + lines_height(line, FACT_LINE, CAPTION_LINES) + 2.6
            })
            .sum(),
        Block::Pairs(pairs) => pairs
            .iter()
            .map(|[_, _, line]| {
                HAIR + 3.4
                    + PAIR_HEADING.size * PAIR_HEADING.leading
                    + 1.0
                    + PAIR_NAME.size * PAIR_NAME.leading
                    + lines_height(line, PAIR_LINE, CAPTION_LINES)
                    + 3.4
            })
            .sum(),
        Block::Tiles(tiles) => tiles.len().div_ceil(2) as f32 * tile_height(),
    })
}

fn tile_height() -> f32 {
    HAIR + 2.6 + TILE_FIGURE.size + TILE_CAPTION.size * TILE_CAPTION.leading + 2.2
}

/// Where each block of a slide goes: its top and its height.
fn lay_out(slide: &Slide) -> Vec<(f32, f32)> {
    let blocks = &slide.blocks;
    let label_height = LABEL.size * LABEL.leading + 1.5;
    let push = blocks.iter().position(|block| matches!(block, Block::Push));
    let fixed: f32 = blocks
        .iter()
        .map(|block| height(block).unwrap_or_else(|| least_height(block)) + space_above(block))
        .sum();
    let flexible = blocks
        .iter()
        .filter(|block| height(block).is_none())
        .count();
    let room = (HEIGHT - TOP - BOTTOM - label_height - fixed).max(0.0);
    // The room that's left goes to the blocks that take it; with none of those, to the push.
    let each_flexible = if flexible > 0 {
        room / flexible as f32
    } else {
        0.0
    };
    let pushed = if flexible == 0 && push.is_some() {
        room
    } else {
        0.0
    };

    let mut placed = Vec::with_capacity(blocks.len());
    let mut y = TOP + label_height;
    for (index, block) in blocks.iter().enumerate() {
        if Some(index) == push {
            y += pushed;
        }
        y += space_above(block);
        let tall = height(block).unwrap_or_else(|| least_height(block) + each_flexible);
        placed.push((y, tall));
        y += tall;
    }
    placed
}

/// Starts slow, ends slow.
fn ease_out(share: f32) -> f32 {
    1.0 - (1.0 - share.clamp(0.0, 1.0)).powi(3)
}

/// A picture of the map that doesn't change while its slide is up.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Layer {
    /// The roads not driven, as dots, for a slide.
    Dots(usize),
    /// Every driven road, for a slide.
    Driven(usize),
}

/// The cover's replay so far: the roads the trips have lit, drawn once each as the replay moves
/// on, so a frame costs what's new in it rather than the whole map again.
struct Replay {
    slide: usize,
    lit: Canvas,
    /// How many of each trip's steps are drawn.
    drawn: Vec<usize>,
}

/// Where the map's grid lands on a slide: a scale and an offset.
#[derive(Clone, Copy)]
struct Fit {
    scale: f32,
    x: f32,
    y: f32,
}

impl Fit {
    fn at(self, point: [f32; 2]) -> [f32; 2] {
        [
            self.x + point[0] * self.scale,
            self.y + point[1] * self.scale,
        ]
    }
}

/// Draws a story's slides at a size. Keeps what it can between frames (the map's still layers,
/// the replay so far), so frames in order are quick; any frame can still be asked for alone.
pub struct Renderer {
    width: u32,
    layers: HashMap<Layer, Canvas>,
    replay: Option<Replay>,
}

impl Renderer {
    /// A renderer for pictures `width` pixels wide (and 16:9 of that tall).
    pub fn new(width: u32) -> Renderer {
        Renderer {
            width,
            layers: HashMap::new(),
            replay: None,
        }
    }

    /// The picture's size in pixels.
    pub fn size(&self) -> (u32, u32) {
        let height = (HEIGHT * self.width as f32 / 100.0).round() as u32;
        (self.width, height)
    }

    /// The slide as it looks once everything on it has arrived.
    pub fn still(&mut self, story: &Story, index: usize) -> Option<Pixmap> {
        // Long past any slide's animations.
        self.frame(story, index, 3600.0)
    }

    /// The slide `seconds` after it came up. `None` when there is no such slide, or the size is
    /// zero or too large to hold.
    pub fn frame(&mut self, story: &Story, index: usize, seconds: f32) -> Option<Pixmap> {
        Some(self.draw(story, index, seconds)?.into_pixmap())
    }

    /// Draws the slide, and gives the canvas it was drawn on (with what text went where).
    fn draw(&mut self, story: &Story, index: usize, seconds: f32) -> Option<Canvas> {
        let slide = story.slides.get(index)?;
        let palette = slide.theme.palette(&story.colours);
        let mut canvas = Canvas::new(self.width, HEIGHT)?;
        canvas.fill(palette.ground);

        let placed = lay_out(slide);
        for (order, (block, (top, tall))) in slide.blocks.iter().zip(placed).enumerate() {
            // Blocks arrive one after another, rising a little into place.
            let arrived = ease_out((seconds - 0.08 * (order + 1) as f32) / 0.55);
            // Not the map: its layers are drawn once where it stands and kept, so a map that
            // moved while arriving would leave them behind (roads beside their dots).
            let rise = if matches!(block, Block::Map { .. }) {
                0.0
            } else {
                (1.0 - arrived) * 3.0
            };
            let top = top + rise;
            self.block(
                &mut canvas,
                story,
                index,
                block,
                &palette,
                [top, tall],
                seconds,
                arrived,
            );
        }

        let label_shown = ease_out(seconds / 0.55);
        let label_y = TOP + baseline(LABEL);
        // The two labels share the line: the right one gets up to about half of it, and the left
        // one what that leaves.
        let mut left_room = INNER;
        if let Some(right) = &slide.label_right {
            let (right, style) = one_line(right, LABEL, INNER * 0.55);
            let wide = text_width(&right, style);
            canvas.text(
                &right,
                100.0 - SIDE - wide,
                label_y,
                style,
                palette.mark,
                label_shown,
            );
            left_room = INNER - wide - 3.0;
        }
        let (left, style) = one_line(&slide.label, LABEL, left_room);
        canvas.text(&left, SIDE, label_y, style, palette.soft, label_shown);
        // The foot's two lines share it as the labels share the top: the right one first, up to
        // two thirds (a name and an address), and the left one in what that leaves.
        let foot_y = HEIGHT - BOTTOM / 2.0 + FOOTER.size * 0.36;
        let mut foot_room = INNER;
        if let Some(right) = &slide.foot_right {
            let (right, style) = one_line(right, FOOTER, INNER * 0.66);
            let wide = text_width(&right, style);
            let x = 100.0 - SIDE - wide;
            canvas.text(&right, x, foot_y, style, palette.soft, label_shown);
            foot_room = INNER - wide - 3.0;
        }
        if let Some(left) = &slide.foot_left {
            let (left, style) = one_line(left, FOOTER, foot_room);
            canvas.text(&left, SIDE, foot_y, style, palette.soft, label_shown);
        }
        progress(&mut canvas, story, index, seconds, &palette);
        Some(canvas)
    }

    // A block needs to know where it is, when it is and what it's drawn with: grouping those
    // into a struct would only move the list.
    #[allow(clippy::too_many_arguments)]
    fn block(
        &mut self,
        canvas: &mut Canvas,
        story: &Story,
        index: usize,
        block: &Block,
        palette: &Palette,
        [top, tall]: [f32; 2],
        seconds: f32,
        shown: f32,
    ) {
        match block {
            Block::Lead(text) => {
                let lines = set(text, LEAD, LEAD_LINES);
                paragraph(canvas, &lines, SIDE, top, palette.ink, shown);
            }
            Block::Small(text) => {
                let lines = set(text, SMALL, SMALL_LINES);
                paragraph(canvas, &lines, SIDE, top, palette.soft, shown);
            }
            Block::Note(text) => {
                let lines = set(text, SMALL, SMALL_LINES);
                paragraph(canvas, &lines, SIDE, top, palette.ink, shown);
            }
            Block::Headline(text) => {
                let lines = set(text, HEADLINE, HEADLINE_LINES);
                paragraph(canvas, &lines, SIDE, top, palette.ink, shown);
            }
            Block::Figure {
                before,
                value,
                after,
                size,
                is_marked,
            } => {
                let counted = (*value as f32 * ease_out(seconds / 1.1)).round() as i64;
                let text = format!("{before}{}{after}", grouped(counted, &story.thousands));
                let style = figure_style(*size);
                let colour = if *is_marked {
                    palette.mark
                } else {
                    palette.ink
                };
                // Heavy digits start a little inside their box: pull the figure to the margin.
                let x = SIDE - size * 0.04;
                canvas.text(&text, x, top + baseline(style), style, colour, shown);
            }
            Block::Title {
                text,
                size,
                is_marked,
            } => {
                let colour = if *is_marked {
                    palette.mark
                } else {
                    palette.ink
                };
                let lines = set_title(text, *size);
                // Heavy letters start a little inside their box: pulled to the margin.
                let x = SIDE - lines.1.size * 0.04;
                paragraph(canvas, &lines, x, top, colour, shown);
            }
            Block::Gap(_) | Block::Push => {}
            Block::Map { view, .. } => {
                self.map(canvas, story, index, view, [top, tall], seconds);
            }
            Block::Laps(laps) => {
                draw_laps(canvas, *laps, [top, tall], palette.ink, shown, seconds);
            }
            Block::Lights => {
                let radius = 9.0;
                let y = top + tall / 2.0;
                for light in 0..3 {
                    let x = SIDE + radius + 1.0 + light as f32 * (radius * 2.0 + 4.5);
                    if light == 1 {
                        canvas.circle(x, y, radius + 1.0, palette.ink, shown);
                    } else {
                        canvas.ring(x, y, radius, 1.8, palette.ink, shown);
                    }
                }
            }
            Block::Stack(rows) => {
                draw_stack(canvas, rows, [top, tall], palette, &story.colours, seconds);
            }
            Block::Ranking(rows) => {
                let mut y = top;
                for (rank, (name, amount)) in rows.iter().enumerate() {
                    let size = RANK_SIZES[rank.min(RANK_SIZES.len() - 1)];
                    let name_style = style(size, 800.0, -0.03, 1.08);
                    let amount_style = style(4.0, 600.0, 0.0, 1.0);
                    canvas.rect(SIDE, y, INNER, HAIR, palette.hairline, shown);
                    let line = y + HAIR + 1.2 + baseline(name_style);
                    let amount_wide = text_width(amount, amount_style);
                    let (name, fitting) = one_line(name, name_style, INNER - amount_wide - 3.0);
                    canvas.text(&name, SIDE, line, fitting, palette.ink, shown);
                    let x = 100.0 - SIDE - amount_wide;
                    canvas.text(amount, x, line, amount_style, palette.soft, shown);
                    y += rank_height(rank);
                }
            }
            Block::Table(rows) => {
                let mut y = top;
                let numbers = TextStyle {
                    has_even_digits: true,
                    ..TABLE
                };
                // The second column starts clear of the widest entry in the first.
                let first_column = rows
                    .iter()
                    .map(|row| text_width(&row[0], numbers))
                    .fold(0.0, f32::max)
                    + 2.0;
                for [count, what, amount] in rows {
                    canvas.rect(SIDE, y, INNER, HAIR, palette.hairline, shown);
                    let line = y + HAIR + 2.6 + baseline(TABLE);
                    canvas.text(count, SIDE, line, numbers, palette.soft, shown);
                    let amount_wide = text_width(amount, numbers);
                    let room = INNER - first_column - amount_wide - 3.0;
                    let (what, fitting) = one_line(what, TABLE, room);
                    canvas.text(
                        &what,
                        SIDE + first_column,
                        line,
                        fitting,
                        palette.ink,
                        shown,
                    );
                    let x = 100.0 - SIDE - amount_wide;
                    canvas.text(amount, x, line, numbers, palette.ink, shown);
                    y += TABLE.size * TABLE.leading + 5.2 + HAIR;
                }
            }
            Block::Facts(facts) => {
                let mut y = top;
                for (figure, line) in facts {
                    canvas.rect(SIDE, y, INNER, HAIR, palette.hairline, shown);
                    y += HAIR + 3.0;
                    let x = SIDE - FACT_FIGURE.size * 0.03;
                    let line_y = y + FACT_FIGURE.size * 0.86;
                    let fitting = fitted(figure, FACT_FIGURE, INNER);
                    canvas.text(figure, x, line_y, fitting, palette.ink, shown);
                    y += FACT_FIGURE.size;
                    let lines = set(line, FACT_LINE, CAPTION_LINES);
                    paragraph(canvas, &lines, SIDE, y, palette.soft, shown);
                    y += set_height(&lines) + 2.6;
                }
            }
            Block::Pairs(pairs) => {
                let mut y = top;
                for [heading, name, line] in pairs {
                    canvas.rect(SIDE, y, INNER, HAIR, palette.hairline, shown);
                    y += HAIR + 3.4;
                    let heading_y = y + baseline(PAIR_HEADING);
                    let (heading, fitting) = one_line(heading, PAIR_HEADING, INNER);
                    canvas.text(&heading, SIDE, heading_y, fitting, palette.soft, shown);
                    y += PAIR_HEADING.size * PAIR_HEADING.leading + 1.0;
                    let name_y = y + baseline(PAIR_NAME);
                    let (name, fitting) = one_line(name, PAIR_NAME, INNER);
                    canvas.text(&name, SIDE, name_y, fitting, palette.ink, shown);
                    y += PAIR_NAME.size * PAIR_NAME.leading;
                    let lines = set(line, PAIR_LINE, CAPTION_LINES);
                    paragraph(canvas, &lines, SIDE, y, palette.soft, shown);
                    y += set_height(&lines) + 3.4;
                }
            }
            Block::Tiles(tiles) => {
                for (number, tile) in tiles.iter().enumerate() {
                    let x = SIDE + (number % 2) as f32 * INNER / 2.0;
                    let y = top + (number / 2) as f32 * tile_height();
                    canvas.rect(x, y, INNER / 2.0, HAIR, palette.hairline, shown);
                    let figure_y = y + HAIR + 2.6 + TILE_FIGURE.size * 0.86;
                    // A tile is half the width, less a little so neighbours don't touch.
                    let room = INNER / 2.0 - 2.0;
                    if tile.is_name {
                        let (name, fitting) = one_line_down_to(&tile.figure, TILE_NAME, room, 0.55);
                        canvas.text(&name, x, figure_y, fitting, palette.mark, shown);
                    } else {
                        // A number is never cut: it shrinks as far as it must.
                        let fitting = fitted(&tile.figure, TILE_FIGURE, room);
                        canvas.text(&tile.figure, x, figure_y, fitting, palette.ink, shown);
                    }
                    let caption_y = y + HAIR + 2.6 + TILE_FIGURE.size + baseline(TILE_CAPTION);
                    let (caption, fitting) = one_line(&tile.caption, TILE_CAPTION, room);
                    canvas.text(&caption, x, caption_y, fitting, palette.soft, shown);
                }
            }
        }
    }

    /// A still layer of the map for a slide, drawn the first time it's asked for.
    fn layer(&mut self, layer: Layer, draw: impl FnOnce(&mut Canvas)) -> Option<&Canvas> {
        if !self.layers.contains_key(&layer) {
            let mut canvas = Canvas::new(self.width, HEIGHT)?;
            draw(&mut canvas);
            self.layers.insert(layer, canvas);
        }
        self.layers.get(&layer)
    }

    fn map(
        &mut self,
        canvas: &mut Canvas,
        story: &Story,
        index: usize,
        view: &MapView,
        [top, tall]: [f32; 2],
        seconds: f32,
    ) {
        let roads = &story.roads;
        if roads.width == 0 || roads.height == 0 {
            return;
        }
        let colours = story.colours;
        let (light, map_dot) = (colours.light, colours.grey(0.175));
        // What part of the grid to show: all of it, or the journey with room around it.
        let (west, north, wide, high) = match view {
            MapView::Journey { from, to, .. } => {
                let (around_x, around_y) = (150.0, 110.0);
                (
                    from[0].min(to[0]) - around_x,
                    from[1].min(to[1]) - around_y,
                    (from[0] - to[0]).abs() + 2.0 * around_x,
                    (from[1] - to[1]).abs() + 2.0 * around_y,
                )
            }
            _ => (0.0, 0.0, roads.width as f32, roads.height as f32),
        };
        let edge = 5.0;
        let scale = ((100.0 - 2.0 * edge) / wide).min((tall - 2.0 * edge) / high);
        let fit = Fit {
            scale,
            x: (100.0 - wide * scale) / 2.0 - west * scale,
            y: top + (tall - high * scale) / 2.0 - north * scale,
        };
        let line = |piece: &[[i32; 2]; 2]| {
            [
                fit.at([piece[0][0] as f32, piece[0][1] as f32]),
                fit.at([piece[1][0] as f32, piece[1][1] as f32]),
            ]
        };

        let dot = (scale * 2.2).max(0.1);
        if let Some(dots) = self.layer(Layer::Dots(index), |layer| {
            for point in &roads.undriven {
                let at = fit.at([point[0] as f32, point[1] as f32]);
                layer.rect(at[0], at[1], dot, dot, map_dot, 1.0);
            }
        }) {
            canvas.layer(dots.pixmap(), 1.0);
        }

        let is_journey = matches!(view, MapView::Journey { .. });
        let (road, road_width) = if is_journey {
            (colours.grey(0.405), 0.38)
        } else {
            (colours.pointing(), 0.32)
        };
        let replayed = seconds / REPLAY_SECONDS;
        if matches!(view, MapView::Replay) && replayed < 1.0 && !roads.trips.is_empty() {
            self.replay(canvas, story, index, fit, replayed);
        } else if let Some(driven) = self.layer(Layer::Driven(index), |layer| {
            layer.lines(roads.driven.iter().map(line), road_width, road, 1.0);
        }) {
            canvas.layer(driven.pixmap(), 1.0);
        }

        let label = style(3.3, 600.0, 0.0, 1.0);
        match view {
            MapView::Journey {
                from,
                from_name,
                to,
                to_name,
            } => {
                let (start, end) = (fit.at(*from), fit.at(*to));
                // A bowed, dotted line from one to the other: the way there isn't known.
                let middle = [
                    (start[0] + end[0]) / 2.0 + (end[1] - start[1]) * 0.12,
                    (start[1] + end[1]) / 2.0 - (end[0] - start[0]) * 0.12,
                ];
                let far = ease_out(seconds / 1.8);
                let length = (end[0] - start[0]).hypot(end[1] - start[1]);
                let dots = (length / 2.4).ceil().max(1.0) as usize;
                for number in 1..dots {
                    let share = number as f32 / dots as f32;
                    if share > far {
                        break;
                    }
                    let a = 1.0 - share;
                    let x = a * a * start[0] + 2.0 * a * share * middle[0] + share * share * end[0];
                    let y = a * a * start[1] + 2.0 * a * share * middle[1] + share * share * end[1];
                    canvas.circle(x, y, 0.5, colours.pointing(), 1.0);
                }
                canvas.circle(start[0], start[1], 1.25, light, 1.0);
                canvas.circle(end[0], end[1], 1.25, light, 1.0);
                // The names stay on the picture, however long they are and wherever the places
                // are: cut to under half the width, and moved in from the edge they'd cross.
                let (from_name, from_style) = one_line(from_name, label, MAP_LABEL_ROOM);
                let x = on_the_picture(start[0] + 2.5, text_width(&from_name, from_style));
                canvas.text(&from_name, x, start[1] - 2.0, from_style, light, 1.0);
                let (to_name, to_style) = one_line(to_name, label, MAP_LABEL_ROOM);
                let wide = text_width(&to_name, to_style);
                let x = on_the_picture(end[0] - 2.5 - wide, wide);
                canvas.text(&to_name, x, end[1] + 4.5, to_style, light, 1.0);
            }
            MapView::Replay | MapView::Whole => {
                if let Some((home, name)) = &story.home {
                    let at = fit.at(*home);
                    canvas.circle(at[0], at[1], 1.1, light, 1.0);
                    if matches!(view, MapView::Replay) {
                        let (name, style) = one_line(name, label, MAP_LABEL_ROOM);
                        let x = on_the_picture(at[0] + 2.2, text_width(&name, style));
                        canvas.text(&name, x, at[1] - 1.7, style, light, 1.0);
                    }
                }
            }
        }
    }

    /// The cover's replay at a share of its time: see `Replay`.
    fn replay(&mut self, canvas: &mut Canvas, story: &Story, index: usize, fit: Fit, share: f32) {
        let roads = &story.roads;
        let (accent, light) = (story.colours.pointing(), story.colours.light);
        let trips = &roads.trips;
        // How many steps of each trip have been travelled by now.
        let travelled: Vec<usize> = trips
            .iter()
            .enumerate()
            .map(|(number, trip)| {
                let starts = number as f32 / trips.len() as f32 * TRIPS_START_WITHIN;
                let lasts = 0.05 + 0.09 * (trip.len() as f32 / 500.0).min(1.0);
                let done = ((share - starts) / lasts).clamp(0.0, 1.0);
                (done * trip.len() as f32).floor() as usize
            })
            .collect();

        // Going back in time (or to another slide) starts the picture again.
        let is_usable = self.replay.as_ref().is_some_and(|replay| {
            replay.slide == index
                && replay.drawn.len() == trips.len()
                && replay
                    .drawn
                    .iter()
                    .zip(&travelled)
                    .all(|(drawn, now)| drawn <= now)
        });
        if !is_usable {
            let Some(lit) = Canvas::new(self.width, HEIGHT) else {
                return;
            };
            self.replay = Some(Replay {
                slide: index,
                lit,
                drawn: vec![0; trips.len()],
            });
        }
        let Some(replay) = self.replay.as_mut() else {
            return;
        };
        let line = |step: &Step| {
            let piece = roads.driven[step.piece as usize];
            [
                fit.at([piece[0][0] as f32, piece[0][1] as f32]),
                fit.at([piece[1][0] as f32, piece[1][1] as f32]),
            ]
        };
        let mut heads: Vec<[f32; 2]> = Vec::new();
        for ((trip, drawn), now) in trips.iter().zip(&mut replay.drawn).zip(&travelled) {
            if now > drawn {
                replay
                    .lit
                    .lines(trip[*drawn..*now].iter().map(line), 0.32, accent, 1.0);
                *drawn = *now;
            }
            if *now > 0 && *now < trip.len() {
                let at = roads.arrival(trip[*now - 1]);
                heads.push(fit.at([at[0] as f32, at[1] as f32]));
            }
        }
        canvas.layer(replay.lit.pixmap(), 1.0);

        // The roads no trip explains (free roaming, detours) arrive together at the end.
        let rest = (share - REST_ARRIVES_AT) / (1.0 - REST_ARRIVES_AT);
        if rest > 0.0
            && let Some(driven) = self.layer(Layer::Driven(index), |layer| {
                let all = roads.driven.iter().map(|piece| {
                    [
                        fit.at([piece[0][0] as f32, piece[0][1] as f32]),
                        fit.at([piece[1][0] as f32, piece[1][1] as f32]),
                    ]
                });
                layer.lines(all, 0.32, accent, 1.0);
            })
        {
            canvas.layer(driven.pixmap(), rest.min(1.0));
        }
        for head in heads {
            canvas.circle(head[0], head[1], 0.65, light, 1.0);
        }
    }
}

/// The most room a place's name gets on the map.
const MAP_LABEL_ROOM: f32 = 42.0;

/// Where a label `wide` wide that wants to start at `x` starts, to stay inside the picture.
fn on_the_picture(x: f32, wide: f32) -> f32 {
    x.min(100.0 - SIDE / 2.0 - wide).max(SIDE / 2.0)
}

/// Something wrong with how a slide is laid out.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// The slide, counted from 0.
    pub slide: usize,
    pub problem: Problem,
    /// The text it's about.
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The slide's blocks need more height than the slide has: the last ones run off its foot.
    TooTall,
    /// A line of text reaches past the slide's left or right edge.
    PastTheEdge,
    /// Two lines of text lie over each other.
    Overlaps,
    /// A text was too long for its place and was cut, with an ellipsis. Not wrong for a name a
    /// save or a mod made long; wrong for one of the story's own sentences.
    Cut,
}

/// Checks every slide of a story as it ends up: that its blocks fit its height, that no text
/// passes the edges or lies over other text, and which texts had to be cut. For tests, and for
/// trying a story's words in a new language.
pub fn check(story: &Story) -> Vec<Finding> {
    let mut findings = Vec::new();
    // The size doesn't matter to where text goes: small is quick.
    let mut renderer = Renderer::new(180);
    for (index, slide) in story.slides.iter().enumerate() {
        let mut found = |problem: Problem, text: &str| {
            findings.push(Finding {
                slide: index,
                problem,
                text: text.to_string(),
            });
        };
        let foot = lay_out(slide).last().map_or(0.0, |(top, tall)| top + tall);
        if foot > HEIGHT - BOTTOM + 0.05 {
            found(Problem::TooTall, &slide.label);
        }
        let Some(canvas) = renderer.draw(story, index, 3600.0) else {
            continue;
        };
        let inks = canvas.inks();
        for (number, ink) in inks.iter().enumerate() {
            if ink.x < 0.5 || ink.x + ink.width > 99.5 {
                found(Problem::PastTheEdge, &ink.text);
            }
            if ink.text.ends_with(ELLIPSIS) {
                found(Problem::Cut, &ink.text);
            }
            if inks[number + 1..].iter().any(|other| lie_over(ink, other)) {
                found(Problem::Overlaps, &ink.text);
            }
        }
    }
    findings
}

/// Whether two lines of text share ground: more than a sliver, both ways.
fn lie_over(a: &Ink, b: &Ink) -> bool {
    let across = (a.x + a.width).min(b.x + b.width) - a.x.max(b.x);
    let down = a.bottom.min(b.bottom) - a.top.max(b.top);
    across > 0.3 && down > 0.3
}

/// Draws set lines, one under another, from `x`.
fn paragraph(
    canvas: &mut Canvas,
    (lines, style): &(Vec<String>, TextStyle),
    x: f32,
    top: f32,
    colour: Colour,
    shown: f32,
) {
    for (number, line) in lines.iter().enumerate() {
        let y = top + number as f32 * style.size * style.leading + baseline(*style);
        canvas.text(line, x, y, *style, colour, shown);
    }
}

/// The bars along the top: one per slide, filled for the ones seen, filling for this one.
fn progress(canvas: &mut Canvas, story: &Story, index: usize, seconds: f32, palette: &Palette) {
    let count = story.slides.len().max(1) as f32;
    let (left, gap, tall) = (4.0, 1.0, 0.7);
    let wide = (100.0 - 2.0 * left - gap * (count - 1.0)) / count;
    for (number, slide) in story.slides.iter().enumerate() {
        let x = left + number as f32 * (wide + gap);
        canvas.rect(x, 3.0, wide, tall, palette.ink, 0.28);
        let filled = match number.cmp(&index) {
            std::cmp::Ordering::Less => 1.0,
            std::cmp::Ordering::Equal => (seconds / slide.seconds).clamp(0.0, 1.0),
            std::cmp::Ordering::Greater => 0.0,
        };
        if filled > 0.0 {
            canvas.rect(x, 3.0, wide * filled, tall, palette.ink, 1.0);
        }
    }
}

/// The globe, and the distance going round it: a line that runs a lap for every lap driven,
/// each on a wider ring, with a dot at its head.
fn draw_laps(
    canvas: &mut Canvas,
    laps: f32,
    [top, tall]: [f32; 2],
    ink: Colour,
    shown: f32,
    seconds: f32,
) {
    let whole = laps.floor().clamp(0.0, 8.0);
    let part = if laps >= 9.0 {
        0.0
    } else {
        laps - laps.floor()
    };
    // The globe and its rings, sized to fit the room there is.
    let outer = tall.min(70.0) / 2.0 - 2.0;
    let globe = outer / (1.3 + (whole + 1.0) * 0.29);
    let centre = [50.0, top + tall / 2.0];
    canvas.circle(centre[0], centre[1], globe, ink, shown);
    let ring = |number: f32| globe * (1.32 + number * 0.29);
    // How many laps the line has run so far: slow away, slow to its stop.
    let share = ((seconds - 0.5) / 2.4).clamp(0.0, 1.0);
    let run = (whole + part) * share * share * (3.0 - 2.0 * share);
    if run <= 0.0 {
        return;
    }
    for number in 0..=whole as usize {
        let on_this_ring = (run - number as f32).min(1.0);
        if on_this_ring <= 0.0 {
            break;
        }
        let radius = ring(number as f32);
        if on_this_ring >= 1.0 {
            canvas.ring(centre[0], centre[1], radius, 1.1, ink, 1.0);
        } else {
            canvas.arc(centre, radius, on_this_ring, 1.1, ink);
        }
    }
    // The head: on the ring being drawn, or at the end of the last one.
    let head_ring = run.floor().min(whole);
    let angle = (run - head_ring) * std::f32::consts::TAU;
    let radius = ring(if part == 0.0 && run >= whole {
        whole - 1.0
    } else {
        head_ring
    });
    canvas.circle(
        centre[0] + radius * angle.sin(),
        centre[1] - radius * angle.cos(),
        1.8,
        ink,
        1.0,
    );
}

fn draw_stack(
    canvas: &mut Canvas,
    rows: &[StackRow],
    [top, tall]: [f32; 2],
    palette: &Palette,
    colours: &Colours,
    seconds: f32,
) {
    if rows.is_empty() {
        return;
    }
    let (least, gap) = (STACK_ROW, STACK_GAP);
    let label = style(4.5, 700.0, 0.0, 1.0);
    // Every row gets room for its text; what's left is shared by weight.
    let spare = (tall - rows.len() as f32 * least - (rows.len() - 1) as f32 * gap).max(0.0);
    let total: f32 = rows.iter().map(|row| row.weight.max(0.0)).sum();
    let mut y = top;
    for (number, row) in rows.iter().enumerate() {
        let share = if total > 0.0 {
            row.weight.max(0.0) / total
        } else {
            0.0
        };
        let high = least + spare * share;
        // Rows grow in from the left, one after another.
        let grown = ease_out((seconds - 0.2 - 0.07 * number as f32) / 0.7);
        let (ground, ink) = if number % 2 == 0 {
            (palette.ink, palette.ground)
        } else {
            (palette.mark, colours.ink_on(palette.mark))
        };
        canvas.rect(SIDE, y, INNER * grown, high, ground, 1.0);
        let line = y + high / 2.0 + label.size * 0.36;
        let amount_wide = text_width(&row.amount, label);
        let (name, fitting) = one_line(&row.name, label, INNER - 8.0 - amount_wide - 3.0);
        canvas.text(&name, SIDE + 4.0, line, fitting, ink, grown);
        let x = 100.0 - SIDE - 4.0 - amount_wide;
        canvas.text(&row.amount, x, line, label, ink, grown);
        y += high + gap;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slide(blocks: Vec<Block>) -> Slide {
        Slide {
            kind: SlideKind::Distance,
            theme: Theme::Black,
            label: "Distance".to_string(),
            label_right: None,
            foot_left: None,
            foot_right: None,
            blocks,
            seconds: 6.0,
        }
    }

    fn story(slides: Vec<Slide>) -> Story {
        Story {
            slides,
            roads: Roads::default(),
            home: None,
            thousands: " ".to_string(),
            colours: Colours::default(),
        }
    }

    #[test]
    fn groups_thousands() {
        assert_eq!(grouped(84312, " "), "84 312");
        assert_eq!(grouped(1_000_000, ","), "1,000,000");
        assert_eq!(grouped(999, ","), "999");
        assert_eq!(grouped(-4500, ","), "-4,500");
        assert_eq!(grouped(0, ","), "0");
    }

    #[test]
    fn blocks_after_a_push_end_at_the_bottom() {
        let slide = slide(vec![
            Block::Headline("Twelve countries".to_string()),
            Block::Push,
            Block::Small("A line at the foot.".to_string()),
        ]);
        let placed = lay_out(&slide);
        let (top, tall) = placed[2];
        assert!((top + tall - (HEIGHT - BOTTOM)).abs() < 0.01);
        // The headline stays at the top.
        assert!(placed[0].0 < 20.0);
    }

    #[test]
    fn a_stack_takes_the_room_between_its_neighbours() {
        let slide = slide(vec![
            Block::Headline("Cargo".to_string()),
            Block::Stack(vec![]),
            Block::Small("A line at the foot.".to_string()),
        ]);
        let placed = lay_out(&slide);
        assert!(placed[1].1 > 80.0);
        let (top, tall) = placed[2];
        assert!((top + tall - (HEIGHT - BOTTOM)).abs() < 0.01);
    }

    #[test]
    fn finds_the_slide_at_a_moment() {
        let story = story(vec![slide(vec![]), slide(vec![]), slide(vec![])]);
        assert_eq!(story.seconds(), 18.0);
        assert_eq!(story.at(0.0), (0, 0.0));
        assert_eq!(story.at(7.5), (1, 1.5));
        assert_eq!(story.at(99.0), (2, 6.0));
    }

    #[test]
    fn draws_a_slide_in_its_colours() {
        let story = story(vec![slide(vec![
            Block::Figure {
                before: String::new(),
                value: 84312,
                after: String::new(),
                size: 22.0,
                is_marked: true,
            },
            Block::Lead("kilometres".to_string()),
        ])]);
        let mut renderer = Renderer::new(270);
        assert_eq!(renderer.size(), (270, 480));
        let picture = renderer.still(&story, 0).expect("draws");
        let pixels = picture.pixels();
        // Mostly the black ground, with the figure in amber and the sentence in white.
        let amber = pixels
            .iter()
            .filter(|p| p.red() > 200 && p.blue() < 90)
            .count();
        let white = pixels.iter().filter(|p| p.blue() > 200).count();
        let black = pixels.iter().filter(|p| p.red() < 30).count();
        assert!(amber > 500, "{amber} amber pixels");
        assert!(white > 100, "{white} white pixels");
        assert!(black > pixels.len() / 2);
        assert!(renderer.still(&story, 1).is_none());
    }

    #[test]
    fn a_name_too_long_shrinks_and_is_then_cut() {
        let room = 40.0;
        // Fits: untouched.
        assert_eq!(
            one_line("Lyon", PAIR_NAME, room),
            ("Lyon".to_string(), PAIR_NAME)
        );
        // A little long: smaller, whole.
        let (text, style) = one_line("Saint-Étienne", PAIR_NAME, room);
        assert_eq!(text, "Saint-Étienne");
        assert!(style.size < PAIR_NAME.size && style.size >= PAIR_NAME.size * SMALLEST_SHARE);
        // Far too long: at the smallest size, cut, and it fits.
        let (text, style) = one_line("Llanfairpwllgwyngyllgogerychwyrndrobwll", PAIR_NAME, room);
        assert!(text.ends_with(ELLIPSIS) && text.starts_with("Llanfair"));
        assert!(text_width(&text, style) <= room);
    }

    #[test]
    fn a_paragraph_keeps_to_its_lines_and_its_width() {
        let long = "word ".repeat(80);
        let (lines, style) = set(&long, SMALL, SMALL_LINES);
        assert_eq!(lines.len(), SMALL_LINES);
        assert!(lines[SMALL_LINES - 1].ends_with(ELLIPSIS));
        assert!(lines.iter().all(|line| text_width(line, style) <= INNER));
        // One word wider than a line: the paragraph goes smaller, and the word is cut if needed.
        let (lines, style) = set("Rindfleischetikettierungsüberwachungsaufgaben", HEADLINE, 3);
        assert!(style.size < HEADLINE.size);
        assert!(lines.iter().all(|line| text_width(line, style) <= INNER));
        // A title takes at most two lines, whatever it says.
        let (lines, style) = set_title("A save with a very long name indeed, typed by hand", 32.0);
        assert!(lines.len() <= TITLE_LINES);
        assert!(lines.iter().all(|line| text_width(line, style) <= INNER));
    }

    /// A slide of every block, each filled with more than it's meant to hold.
    fn overfull(blocks: Vec<Block>) -> Story {
        let mut slide = slide(blocks);
        slide.foot_left =
            Some("A title someone typed that goes on and on and on and on and on".to_string());
        slide.foot_right =
            Some("Made with a program whose name goes on and on and on and on".to_string());
        slide.label = "A label far longer than a label has any business being, really".to_string();
        slide.label_right = Some("A SAVE NAMED AT SOME LENGTH BY SOMEONE".to_string());
        story(vec![slide])
    }

    fn problems(story: &Story) -> Vec<Finding> {
        check(story)
            .into_iter()
            .filter(|finding| finding.problem != Problem::Cut)
            .collect()
    }

    #[test]
    fn nothing_overlaps_or_leaves_the_slide_however_long_the_text() {
        let long = "Saint-Alban-du-Rhône to Llanfairpwllgwyngyll and back by way of everywhere";
        let sentence =
            "A sentence that goes on for rather longer than it was ever meant to. ".repeat(4);
        let row = |name: &str| StackRow {
            name: name.to_string(),
            amount: "1,234,567 km".to_string(),
            weight: 1.0,
        };
        let stories = [
            overfull(vec![
                Block::Headline(long.to_string()),
                Block::Stack((0..6).map(|_| row(long)).collect()),
                Block::Small(sentence.clone()),
            ]),
            overfull(vec![
                Block::Headline(long.to_string()),
                Block::Small(sentence.clone()),
                Block::Push,
                Block::Ranking(
                    (0..6)
                        .map(|_| (long.to_string(), "1,234".to_string()))
                        .collect(),
                ),
            ]),
            overfull(vec![
                Block::Figure {
                    before: "€".to_string(),
                    value: 987_654_321_000,
                    after: String::new(),
                    size: fitting_size("€987,654,321,000", 23.0),
                    is_marked: false,
                },
                Block::Lead(sentence.clone()),
                Block::Push,
                Block::Table(
                    (0..5)
                        .map(|_| {
                            [
                                "1,234×".to_string(),
                                long.to_string(),
                                "€1,234,567".to_string(),
                            ]
                        })
                        .collect(),
                ),
            ]),
            overfull(vec![
                Block::Headline(long.to_string()),
                Block::Push,
                Block::Facts(
                    (0..3)
                        .map(|_| ("123,456,789,000 gal".to_string(), sentence.clone()))
                        .collect(),
                ),
            ]),
            overfull(vec![
                Block::Lead(long.to_string()),
                Block::Push,
                Block::Pairs(
                    (0..2)
                        .map(|_| [long.to_string(), long.to_string(), sentence.clone()])
                        .collect(),
                ),
            ]),
            overfull(vec![
                Block::Lead(long.to_string()),
                Block::Title {
                    text: long.to_string(),
                    size: 24.0,
                    is_marked: false,
                },
                Block::Lights,
                Block::Note(sentence.clone()),
            ]),
            overfull(vec![
                Block::Gap(86.0),
                Block::Push,
                Block::Tiles(
                    (0..6)
                        .map(|number| Tile {
                            figure: if number == 5 {
                                long.to_string()
                            } else {
                                "123,456,789,000".to_string()
                            },
                            caption: long.to_string(),
                            is_name: number == 5,
                        })
                        .collect(),
                ),
            ]),
        ];
        for story in &stories {
            assert_eq!(problems(story), [], "{:?}", story.slides[0].blocks);
            // And it does cut: these are far too long to pass whole.
            assert!(
                check(story)
                    .iter()
                    .any(|finding| finding.problem == Problem::Cut)
            );
        }
    }

    #[test]
    fn a_places_name_stays_on_the_map() {
        let mut story = mapped_story();
        let long = "Llanfairpwllgwyngyllgogerychwyrndrobwllllantysiliogogogoch".to_string();
        // Both places in a corner, where a name would leave the picture.
        story.slides[0].blocks = vec![Block::Map {
            view: MapView::Journey {
                from: [0.0, 0.0],
                from_name: long.clone(),
                to: [100.0, 150.0],
                to_name: long.clone(),
            },
            height: 92.0,
        }];
        story.home = Some(([100.0, 150.0], long));
        assert_eq!(problems(&story), []);
        story.slides[0].blocks = vec![Block::Map {
            view: MapView::Replay,
            height: 92.0,
        }];
        assert_eq!(problems(&story), []);
    }

    #[test]
    fn the_check_sees_what_is_wrong() {
        // More blocks than a slide is tall.
        let tall = story(vec![slide(vec![Block::Gap(120.0), Block::Gap(60.0)])]);
        assert_eq!(check(&tall)[0].problem, Problem::TooTall);
        // Two lines set on the same spot.
        let a = Ink {
            text: "one".to_string(),
            x: 10.0,
            width: 30.0,
            top: 10.0,
            bottom: 14.0,
        };
        let over = Ink {
            x: 35.0,
            ..a.clone()
        };
        let beside = Ink {
            x: 41.0,
            ..a.clone()
        };
        let below = Ink {
            top: 15.0,
            bottom: 19.0,
            ..a.clone()
        };
        assert!(lie_over(&a, &over));
        assert!(!lie_over(&a, &beside) && !lie_over(&a, &below));
    }

    #[test]
    fn long_text_shrinks_to_its_room() {
        let name = "Clermont-Ferrand to Clermont-Ferrand and back again";
        assert!(text_width(name, PAIR_NAME) > INNER);
        let fitting = fitted(name, PAIR_NAME, INNER);
        assert!(fitting.size < PAIR_NAME.size);
        assert!(text_width(name, fitting) <= INNER + 0.01);
        // What fits already is left as it is.
        assert_eq!(fitted("Lyon to Rome", PAIR_NAME, INNER), PAIR_NAME);
    }

    /// A small invented map: one driven road and one not.
    fn mapped_story() -> Story {
        let line = |id: u64, from: [f32; 2], to: [f32; 2]| gamedata::MapLine {
            id,
            from,
            from_direction: [0.0, 0.0],
            to,
            to_direction: [0.0, 0.0],
        };
        let lines = [
            line(1, [0.0, 0.0], [20_000.0, 30_000.0]),
            line(2, [20_000.0, 0.0], [0.0, 30_000.0]),
        ];
        let driven = std::collections::HashSet::from([1]);
        let mut story = story(vec![slide(vec![Block::Map {
            view: MapView::Whole,
            height: 100.0,
        }])]);
        story.roads = Roads::new(&lines, &driven);
        story
    }

    #[test]
    fn the_map_is_the_same_whenever_its_first_frame_was_drawn() {
        let story = mapped_story();
        // One renderer draws the slide's first moment and then its end, as a film does; the
        // other only the end. The map's kept layers must not remember the first moment.
        let mut filming = Renderer::new(180);
        filming.frame(&story, 0, 0.0).expect("draws");
        let after_filming = filming.still(&story, 0).expect("draws");
        let alone = Renderer::new(180).still(&story, 0).expect("draws");
        assert_eq!(after_filming.data(), alone.data());
        // And there is a map on it: amber road, and dots.
        let amber = alone
            .pixels()
            .iter()
            .filter(|p| p.red() > 200 && p.blue() < 90)
            .count();
        assert!(amber > 20, "{amber} amber pixels");
    }

    #[test]
    fn the_line_round_the_globe_runs_as_the_slide_plays() {
        let story = story(vec![slide(vec![Block::Laps(2.9)])]);
        let mut renderer = Renderer::new(180);
        let mut ink = |seconds: f32| {
            let picture = renderer.frame(&story, 0, seconds).expect("draws");
            picture.pixels().iter().filter(|p| p.red() > 128).count()
        };
        // More of the line at each moment, until it's all there.
        let (start, early, later, done) = (ink(0.6), ink(1.2), ink(2.0), ink(60.0));
        assert!(
            start < early && early < later && later < done,
            "{start} {early} {later} {done}"
        );
    }

    #[test]
    fn the_accent_is_made_to_stand_out_on_a_light_story() {
        let usual = Colours::default();
        // On the dark ground it's used as it is.
        assert_eq!(usual.pointing(), usual.accent);
        // A light story: the two swapped. Amber on white is too pale to draw with.
        let light = Colours {
            dark: usual.light,
            light: usual.dark,
            ..usual
        };
        assert_ne!(light.pointing(), light.accent);
        assert!(contrast(light.dark, light.pointing()) >= 2.6);
    }

    #[test]
    fn every_ground_gets_ink_that_reads_on_it() {
        // A dark accent takes light ink, a bright one dark.
        let navy = Colours {
            accent: Colour(20, 30, 90),
            ..Colours::default()
        };
        assert_eq!(Theme::Amber.palette(&navy).ink, navy.light);
        let lime = Colours {
            accent: Colour(182, 226, 58),
            ..Colours::default()
        };
        assert_eq!(Theme::Amber.palette(&lime).ink, lime.dark);
        // As it was drawn before the colours could be chosen.
        let usual = Colours::default();
        assert_eq!(Theme::Amber.palette(&usual).ink, usual.dark);
        assert_eq!(Theme::Red.palette(&usual).ink, usual.light);
        assert_eq!(Theme::Black.palette(&usual).mark, usual.accent);
    }

    #[test]
    fn a_figure_counts_up() {
        let story = story(vec![slide(vec![Block::Figure {
            before: String::new(),
            value: 888_888,
            after: String::new(),
            size: 20.0,
            is_marked: false,
        }])]);
        let mut renderer = Renderer::new(180);
        let early = renderer.frame(&story, 0, 0.3).expect("draws");
        let done = renderer.still(&story, 0).expect("draws");
        assert_ne!(early.data(), done.data());
    }
}
