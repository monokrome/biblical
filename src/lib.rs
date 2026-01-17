pub mod config;
pub mod model;
pub mod notes;
pub mod parse;
pub mod render;
pub mod sources;
pub mod tui;

pub use config::Config;
pub use model::{Book, BookId, Chapter, Morphology, Reference, Verse, Word};
