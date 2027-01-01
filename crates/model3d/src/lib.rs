//! The game's own 3D models, put together into the truck a save has and drawn to pixels: the
//! preview in a truck's panel. Read from the installed game when asked for, never copied.
//!
//! `Library` reads files and keeps them, `Scene::assemble` puts a truck together from its parts,
//! and `Scene::draw` draws it. Everything runs on the processor, off the app's own thread.

mod draw;
mod library;
mod material;
mod maths;
mod model;
mod scene;
mod workshop;

pub use draw::{Paint, View};
pub use library::{Library, ModelPart};
pub use scene::Scene;
pub use workshop::{Choice, Workshop, worn_parts};
