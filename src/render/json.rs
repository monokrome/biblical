use std::io::Write;

use super::{Renderer, Result};
use crate::model::{Book, Chapter, Verse};

pub struct JsonRenderer {
    pretty: bool,
}

impl JsonRenderer {
    pub fn new() -> Self {
        Self { pretty: true }
    }

    pub fn compact() -> Self {
        Self { pretty: false }
    }
}

impl Default for JsonRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer for JsonRenderer {
    fn render_book<W: Write>(&self, book: &Book, writer: &mut W) -> Result<()> {
        if self.pretty {
            serde_json::to_writer_pretty(writer, book)?;
        } else {
            serde_json::to_writer(writer, book)?;
        }
        Ok(())
    }

    fn render_chapter<W: Write>(&self, chapter: &Chapter, writer: &mut W) -> Result<()> {
        if self.pretty {
            serde_json::to_writer_pretty(writer, chapter)?;
        } else {
            serde_json::to_writer(writer, chapter)?;
        }
        Ok(())
    }

    fn render_verse<W: Write>(&self, verse: &Verse, writer: &mut W) -> Result<()> {
        if self.pretty {
            serde_json::to_writer_pretty(writer, verse)?;
        } else {
            serde_json::to_writer(writer, verse)?;
        }
        Ok(())
    }
}
