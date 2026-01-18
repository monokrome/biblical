mod book_mappings;
mod byzantine;
mod csv;
mod gloss;
mod kjv_strongs;
mod lxx;
mod nag_hammadi;
mod osis;
mod translation;
pub mod xml_utils;

pub use byzantine::ByzantineParser;
pub use self::csv::CsvParser;
pub use gloss::{GlossIndex, WordGloss};
pub use kjv_strongs::{StudyNote, TaggedTranslationIndex, TaggedVerse, TaggedWord};
pub use lxx::LxxParser;
pub use nag_hammadi::NagHammadiParser;
pub use osis::OsisParser;
pub use translation::TranslationIndex;

use crate::model::Book;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("xml error: {0}")]
    Xml(#[from] quick_xml::Error),
    #[error("csv error: {0}")]
    Csv(String),
    #[error("invalid format: {0}")]
    InvalidFormat(String),
    #[error("missing field: {0}")]
    MissingField(String),
}

pub type Result<T> = std::result::Result<T, ParseError>;

pub trait Parser {
    fn parse_file(&self, path: &Path) -> Result<Book>;
    fn parse_directory(&self, path: &Path) -> Result<Vec<Book>>;
}
