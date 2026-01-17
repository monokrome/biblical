mod html;
mod json;
mod markdown;
mod plaintext;

pub use self::html::HtmlRenderer;
pub use self::json::JsonRenderer;
pub use self::markdown::MarkdownRenderer;
pub use self::plaintext::PlaintextRenderer;

use crate::model::{Book, Chapter, Verse};
use std::io::Write;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, RenderError>;

pub trait Renderer {
    fn render_book<W: Write>(&self, book: &Book, writer: &mut W) -> Result<()>;
    fn render_chapter<W: Write>(&self, chapter: &Chapter, writer: &mut W) -> Result<()>;
    fn render_verse<W: Write>(&self, verse: &Verse, writer: &mut W) -> Result<()>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Plaintext,
    Markdown,
    Html,
}

impl std::str::FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "json" => Ok(Self::Json),
            "text" | "txt" | "plaintext" => Ok(Self::Plaintext),
            "md" | "markdown" => Ok(Self::Markdown),
            "html" => Ok(Self::Html),
            _ => Err(format!("unknown format: {}", s)),
        }
    }
}
