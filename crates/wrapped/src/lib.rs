//! A career as a story of pictures ("Wrapped"): what a save says about a career, drawn as a run
//! of slides and written out as PNGs or, through ffmpeg, as a film.
//!
//! - [`summary`] reads the numbers from a save.
//! - [`Roads`] makes the game's map ready to draw small, and routes the deliveries along the
//!   driven roads as trips.
//! - [`slides`] writes the story's script: which slides a career gets and what goes on each,
//!   with every name from a [`Names`] and every sentence from a [`Words`].
//! - [`Story`] is the slides as data, and [`Renderer`] draws one at a moment of its time.
//! - [`check`] finds what's wrong with a story's layout: text that overlaps, is cut, or leaves
//!   the slide.
//! - [`write_png`] and [`write_film`] put pictures on disk.
//!
//! No wording lives here: whoever asks for the story supplies its [`Words`] (the app, from its
//! own text in the player's language; `examples/wrapped.rs`, in English, to try it out).
//! Nothing here needs a window or a GPU, so the same code serves the app's preview, an export,
//! and a test.

mod export;
pub mod line_break;
mod paint;
mod roads;
mod script;
mod story;
mod summary;

pub use export::{ExportError, Film, find_ffmpeg, write_film, write_png};
pub use paint::{Colour, TextStyle, text_width};
pub use roads::{Point, Roads, Step};
pub use script::{
    Caption, ClassFacts, DriverClass, Label, Names, Options, Words, class_facts, driver_class,
    journeys, slides,
};
pub use story::{
    Block, Colours, Finding, HEIGHT, MapView, Problem, Renderer, Slide, SlideKind, StackRow, Story,
    Theme, Tile, check, fitting_size, fitting_title_size, grouped,
};
pub use summary::{OffenceKind, Offences, Summary, Tally, summary};
/// A drawn picture: what [`Renderer`] gives and [`write_png`] takes.
pub use tiny_skia::Pixmap;
